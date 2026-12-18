# DESIGN.md lock format

Fixed section order so any session can read a lock back without
hunting. One lock per surface (a multi-product repo keeps an index
lock naming the per-surface files).

```
# <Surface> — Design Lock
Class: Persuade | Operate | Read | Experience
Parameters: variance <n> / motion <n> / density <n> (baselines: parameters.md)

## Palette
<value> — <semantic role> — <where it may appear>
## Type
<family> — <roles> — scale <ratio>
## Space
base <unit>, steps <rhythm>
## Shape
<radius scale or the documented mixed rule>
## Elevation
<shadow/outline set, tied to palette>
## Platform
target: Wayland-first; portal services: <file chooser / share /
notifications, or none>; Linux/Wayland: xdg-desktop-portal
(Hyprland); Android: <native adapter or limitation>; Windows:
<native adapter or limitation>; X11-only assumptions: none
## Motion
durations <set>, easings <set>, allowed movers: <list>
## Locked
- <decision> — <one-line reason>
## Rejected
- <direction considered> — <why dropped>
## History
- <date> — <what changed and why>
```

Token layers, always three where they exist: **primitive** (raw
values), **semantic** (roles: page background, raised surface,
primary text, muted text, border, focus ring, positive, destructive),
**component** (only where a repeated need is proven). Names describe
purpose, not appearance (`surface-raised`, not `pale-grey-card`).

Slint surfaces: primitives live in the theme singleton; the lock's
palette section names the theme properties. Web surfaces: CSS custom
properties under the same role names, so one lock vocabulary covers
both stacks.

The Platform section names service contracts, not platform APIs:
for example, `file chooser` is the contract, `xdg-desktop-portal`
on Linux/Wayland is one adapter, and Android/Windows use their
native equivalents under the same contract. A missing equivalent is
recorded as a limitation with its declared fallback.
