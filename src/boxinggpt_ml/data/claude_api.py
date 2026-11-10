"""Labelling through the Claude API: client, image blocks, a tool loop with JSON answers, cost.

The key (`ANTHROPIC_API_KEY`) and, for keys not scoped to a workspace, the
workspace id (`ANTHROPIC_WORKSPACE_ID`) come from the environment, else from
`.env.local` of the planning repo.
"""

from __future__ import annotations

import base64
import json
import os
import threading
from collections.abc import Callable
from pathlib import Path
from typing import Any

import anthropic

from boxinggpt_ml.env import ROOT

# Dollars per million tokens (input, output, cache read), Claude API list prices.
PRICES = {"claude-opus-5-5": (4.0, 20.0, 0.2), "claude-sonnet-5-5": (2.0, 10.0, 0.2)}


def setting(name: str) -> str | None:
    """From the environment, else from `.env.local` of the planning repo."""
    if os.environ.get(name):
        return os.environ[name]
    env_file = ROOT.parent / ".env.local"
    if env_file.exists():
        for line in env_file.read_text().splitlines():
            if line.startswith(f"{name}="):
                return line.split("=", 1)[1].strip().strip('"')
    return None


def make_client() -> anthropic.Anthropic:
    """Client with retries; adds the workspace header when a workspace id is set."""
    key = setting("ANTHROPIC_API_KEY")
    if not key:
        raise SystemExit("ANTHROPIC_API_KEY missing")
    workspace = setting("ANTHROPIC_WORKSPACE_ID")
    headers = {"anthropic-workspace-id": workspace} if workspace else None
    return anthropic.Anthropic(api_key=key, max_retries=4, default_headers=headers)


def image_block(path: Path) -> dict[str, Any]:
    """A JPEG file as an image content block."""
    data = base64.standard_b64encode(path.read_bytes()).decode()
    return {"type": "image", "source": {"type": "base64", "media_type": "image/jpeg", "data": data}}


class Usage:
    """Thread safe token sums and their cost."""

    def __init__(self, model: str, effort: str) -> None:
        self.model, self.effort = model, effort
        self.sums = {"input": 0, "output": 0, "cache_read": 0, "cache_write": 0, "requests": 0, "tool_calls": 0}
        self._lock = threading.Lock()

    def add(self, **parts: int) -> None:
        with self._lock:
            for k, v in parts.items():
                self.sums[k] += v

    def cost(self) -> float:
        pin, pout, pcache = PRICES.get(self.model, (4.0, 20.0, 0.2))
        s = self.sums
        return (s["input"] * pin + s["cache_write"] * pin * 1.25 + s["cache_read"] * pcache + s["output"] * pout) / 1e6

    def report(self, **extra: object) -> dict[str, object]:
        return {**self.sums, "model": self.model, "effort": self.effort, **extra, "cost_usd": round(self.cost(), 2)}


def ask(
    client: anthropic.Anthropic,
    usage: Usage,
    system: str,
    content: list[dict[str, Any]],
    schema: dict[str, Any],
    tools: list[dict[str, Any]] | None = None,
    run_tool: Callable[[str, dict[str, Any]], list[dict[str, Any]] | str] | None = None,
    max_tool_calls: int = 0,
) -> Any:
    """One question with a cached system prompt; tool calls run through `run_tool`
    until the model answers. Returns the parsed JSON answer."""
    messages: list[Any] = [{"role": "user", "content": content}]
    sys_blocks: Any = [{"type": "text", "text": system, "cache_control": {"type": "ephemeral"}}]
    output_config: Any = {"effort": usage.effort, "format": {"type": "json_schema", "schema": schema}}
    tool_defs: Any = tools or []
    # The growing tool conversation is cached too; a single question only caches the system prompt.
    tail_cache: Any = {"type": "ephemeral"} if tools else anthropic.omit
    calls_made = 0
    while True:
        r = client.messages.create(
            model=usage.model,
            max_tokens=16000,
            system=sys_blocks,
            tools=tool_defs,
            messages=messages,
            output_config=output_config,
            cache_control=tail_cache,
        )
        usage.add(
            input=r.usage.input_tokens,
            output=r.usage.output_tokens,
            cache_read=r.usage.cache_read_input_tokens or 0,
            cache_write=r.usage.cache_creation_input_tokens or 0,
            requests=1,
        )
        if r.stop_reason == "refusal":
            raise RuntimeError("refusal")
        calls = [b for b in r.content if b.type == "tool_use"]
        if r.stop_reason != "tool_use" or not calls or run_tool is None:
            return json.loads(next(b.text for b in r.content if b.type == "text"))
        messages.append({"role": "assistant", "content": r.content})
        results: list[Any] = []
        for c in calls:
            calls_made += 1
            if calls_made > max_tool_calls:
                msg = f"No tool calls left ({max_tool_calls} used). Answer now."
                results.append({"type": "tool_result", "tool_use_id": c.id, "content": msg, "is_error": True})
                continue
            try:
                out = run_tool(c.name, dict(c.input))  # type: ignore[arg-type]
                results.append({"type": "tool_result", "tool_use_id": c.id, "content": out})
                usage.add(tool_calls=1)
            except (ValueError, KeyError, IndexError) as e:
                results.append({"type": "tool_result", "tool_use_id": c.id, "content": str(e), "is_error": True})
        messages.append({"role": "user", "content": results})
