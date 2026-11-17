"""`strike-spotter`: causal dilated temporal convolution on keypoint features.

Input `[batch, 60, 2, 60]` (30 Hz window of 2 s, fighters, features); a shared
encoder per fighter. Output `probs` `[batch, 2, 2]`: per fighter the
probability that a left or right arm extension starts 0.5 s before the window
end; with the feint head a second output `feints` of the same shape.

`fuse` lets each fighter's head also see the opponent's encoding (own and
opponent state at the evaluated step), so a reaction of the opponent can
support a punch and the opponent's own punch does not fire for the wrong fighter.

`early_fuse` gives the encoder of each fighter the opponent's features at every
step as well (own then opponent, 120 values per step), so the course of the
opponent's reaction over the window is seen, not only the state at its end.
The input stays `[batch, 60, 2, 60]`.

`motion` > 0 adds the image branch: after the 60 pose features each step
carries a motion flag and `motion` optical flow features (data/motion.py) or
DINOv2 image features (data/dino.py), normalised and projected to `motion_proj` values before the shared encoder;
they count only where the flag is set.
"""

from __future__ import annotations

from typing import cast

import torch
from torch import nn

from boxinggpt_ml.data.fighters import L_ELBOW, L_SHOULDER, L_WRIST, R_ELBOW, R_SHOULDER, R_WRIST
from boxinggpt_ml.data.strike_features import LOOKAHEAD, N_FEAT, WINDOW


def arm_geometry(feat: torch.Tensor, shoulder: int, elbow: int, wrist: int) -> torch.Tensor:
    """[..., 5] of one arm from the 60 keypoint features of a fighter (`strike_features` layout, body units):
    cos of the elbow angle, forearm angle to the vertical (cos, +1 pointing up), wrist height above the
    shoulder, reach (wrist to shoulder over upper arm plus forearm) and the flag that all three points exist."""
    sh, el, wr = (feat[..., 2 * j : 2 * j + 2] for j in (shoulder, elbow, wrist))
    ok = feat[..., 34 + shoulder] * feat[..., 34 + elbow] * feat[..., 34 + wrist]
    u, f = el - sh, wr - el
    nu, nf = u.norm(dim=-1).clamp_min(1e-3), f.norm(dim=-1).clamp_min(1e-3)
    elbow_cos = -(u * f).sum(-1) / (nu * nf)
    vert = -f[..., 1] / nf  # image y points down
    height = sh[..., 1] - wr[..., 1]
    reach = (wr - sh).norm(dim=-1) / (nu + nf)
    return torch.stack([elbow_cos * ok, vert * ok, height * ok, reach * ok, ok], dim=-1)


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


class GloveNet(nn.Module):
    """Small convolution net: grey glove crops [N, side * side] (0..1) to [N, out]; each crop
    is normalised to zero mean and unit spread first (lighting differs between halls).
    Strided convolutions instead of pooling, in chunks (MPS limits pooling on big batches)."""

    CHUNK = 16384

    def __init__(self, side: int, out: int, dropout: float) -> None:
        super().__init__()
        self.side = side
        self.conv = nn.Sequential(
            nn.Conv2d(1, 16, 3, padding=1),
            nn.GELU(),
            nn.Conv2d(16, 32, 3, stride=2, padding=1),
            nn.GELU(),
            nn.Conv2d(32, 32, 3, stride=2, padding=1),
            nn.GELU(),
        )
        self.head = nn.Sequential(nn.Linear(32, out), nn.GELU(), nn.Dropout(dropout))

    def forward(self, crops: torch.Tensor) -> torch.Tensor:
        c = crops.reshape(-1, 1, self.side, self.side)
        mu = c.mean(dim=(2, 3), keepdim=True)
        sd = (c - mu).pow(2).mean(dim=(2, 3), keepdim=True).sqrt()
        c = (c - mu) / (sd + 0.05)
        feats = [self.conv(part).mean(dim=(2, 3)) for part in torch.split(c, self.CHUNK)]
        return self.head(torch.cat(feats))


class StrikeSpotter(nn.Module):
    def __init__(
        self,
        channels: int = 64,
        dilations: tuple[int, ...] = (1, 2, 4, 8, 16),
        dropout: float = 0.1,
        fuse: bool = False,
        feints: bool = False,
        window: int = WINDOW,
        motion: int = 0,
        motion_proj: int = 24,
        glove: int = 0,
        glove_proj: int = 16,
        early_fuse: bool = False,
        geom: bool = False,
    ) -> None:
        super().__init__()
        self.window = window
        self.fuse = fuse
        self.early_fuse = early_fuse
        self.geom = geom
        self.feints = feints
        self.motion = motion
        self.glove = glove
        self.n_out = 4 if feints else 2
        image = motion or 2 * glove * glove
        self.n_in = N_FEAT + (1 + image if image else 0)
        if motion:
            self.motion_net = nn.Sequential(
                nn.LayerNorm(motion), nn.Linear(motion, motion_proj), nn.GELU(), nn.Dropout(dropout)
            )
        elif glove:
            self.glove_net = GloveNet(glove, glove_proj, dropout)
        proj = motion_proj if motion else 2 * glove_proj if glove else 0
        per_fighter = N_FEAT + (1 + proj if proj else 0) + (10 if geom else 0)
        self.inp = nn.Conv1d(2 * per_fighter if early_fuse else per_fighter, channels, 1)
        self.blocks = nn.Sequential(*[CausalBlock(channels, d, dropout) for d in dilations])
        if fuse:
            self.mix = nn.Sequential(nn.Linear(2 * channels, channels), nn.GELU(), nn.Dropout(dropout))
        self.out = nn.Linear(channels, self.n_out)

    def __setstate__(self, state: dict[str, object]) -> None:
        super().__setstate__(state)
        # Models saved before the image branch existed (teachers) have no motion input.
        self.__dict__.setdefault("motion", 0)
        self.__dict__.setdefault("glove", 0)
        self.__dict__.setdefault("n_in", N_FEAT)
        self.__dict__.setdefault("early_fuse", False)
        self.__dict__.setdefault("geom", False)

    def logits_all(self, x: torch.Tensor) -> torch.Tensor:
        """Logits `[batch, 2 fighters, n_out]` (strike left, right, then feint left, right)."""
        b = x.shape[0]
        if self.motion:
            flag = x[..., N_FEAT : N_FEAT + 1]
            x = torch.cat([x[..., : N_FEAT + 1], self.motion_net(x[..., N_FEAT + 1 :]) * flag], dim=-1)
        elif self.glove:
            # Both glove crops of every step and fighter through the same small net.
            flag = x[..., N_FEAT : N_FEAT + 1]
            crops = x[..., N_FEAT + 1 :].reshape(-1, self.glove * self.glove)
            emb = self.glove_net(crops).reshape(*x.shape[:-1], -1)
            x = torch.cat([x[..., : N_FEAT + 1], emb * flag], dim=-1)
        if self.geom:
            kp = x[..., :N_FEAT]
            x = torch.cat(
                [x, arm_geometry(kp, L_SHOULDER, L_ELBOW, L_WRIST), arm_geometry(kp, R_SHOULDER, R_ELBOW, R_WRIST)],
                dim=-1,
            )
        if self.early_fuse:
            # Each fighter's step vector: own values, then the opponent's.
            x = torch.cat([x, x[:, :, [1, 0]]], dim=-1)
        # [b, T, 2, F] -> [b * 2, F, T]: the same encoder for both fighters.
        z = x.permute(0, 2, 3, 1).reshape(b * 2, x.shape[-1], self.window)
        h = self.blocks(self.inp(z))[:, :, -1].reshape(b, 2, -1)
        if self.fuse:
            h = self.mix(torch.cat([h, h.flip(1)], dim=2))
        return self.out(h)

    def logits(self, x: torch.Tensor) -> torch.Tensor:
        """Strike logits `[batch, 2 fighters, 2 hands]`."""
        return self.logits_all(x)[..., :2]

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        """Strike probabilities `[batch, 2, 2]`."""
        return torch.sigmoid(self.logits(x))


class Ensemble(nn.Module):
    """Mean probabilities of several models (exported as one graph)."""

    def __init__(self, models: list[StrikeSpotter], lookahead: int = LOOKAHEAD) -> None:
        super().__init__()
        self.lookahead = lookahead
        self.models = nn.ModuleList(models)
        self.feints = all(m.feints for m in models)
        self.window = models[0].window

    def forward(self, x: torch.Tensor) -> tuple[torch.Tensor, ...]:
        members = cast(list[StrikeSpotter], list(self.models))
        p = torch.stack([torch.sigmoid(m.logits_all(x)) for m in members]).mean(0)
        return (p[..., :2], p[..., 2:4]) if self.feints else (p[..., :2],)
