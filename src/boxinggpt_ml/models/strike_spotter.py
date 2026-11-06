"""`strike-spotter` v1: causal dilated temporal convolution on keypoint features.

Input `[batch, 60, 2, 60]` (30 Hz window of 2 s, fighters, features); a shared
encoder per fighter; output `[batch, 2, 2]`: per fighter the probability that a
left or right arm extension starts 0.5 s before the window end.
"""

from __future__ import annotations

import torch
from torch import nn

from boxinggpt_ml.data.strike_features import N_FEAT, WINDOW


class CausalBlock(nn.Module):
    def __init__(self, ch: int, dilation: int, dropout: float) -> None:
        super().__init__()
        # Causal: pad both sides inside the convolution, drop the look-ahead outputs.
        self.pad = 2 * dilation
        self.conv1 = nn.Conv1d(ch, ch, 3, dilation=dilation, padding=self.pad)
        self.conv2 = nn.Conv1d(ch, ch, 3, dilation=dilation, padding=self.pad)
        self.norm1 = nn.BatchNorm1d(ch)
        self.norm2 = nn.BatchNorm1d(ch)
        self.drop = nn.Dropout(dropout)
        self.act = nn.GELU()

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        t = x.shape[-1]
        y = self.act(self.norm1(self.conv1(x)[..., :t]))
        y = self.drop(y)
        y = self.norm2(self.conv2(y)[..., :t])
        return self.act(x + y)


class StrikeSpotter(nn.Module):
    def __init__(self, channels: int = 64, dilations: tuple[int, ...] = (1, 2, 4, 8, 16), dropout: float = 0.1) -> None:
        super().__init__()
        self.inp = nn.Conv1d(N_FEAT, channels, 1)
        self.blocks = nn.Sequential(*[CausalBlock(channels, d, dropout) for d in dilations])
        self.head = nn.Conv1d(channels, 2, 1)

    def logits(self, x: torch.Tensor) -> torch.Tensor:
        """Logits `[batch, 2 fighters, 2 hands]` at the last step of the window."""
        b = x.shape[0]
        # [b, T, 2, F] -> [b * 2, F, T]: the same encoder for both fighters.
        z = x.permute(0, 2, 3, 1).reshape(b * 2, N_FEAT, WINDOW)
        z = self.head(self.blocks(self.inp(z)))[:, :, -1]
        return z.reshape(b, 2, 2)

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        return torch.sigmoid(self.logits(x))
