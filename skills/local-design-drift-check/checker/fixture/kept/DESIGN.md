# Fixture Pass — Design Lock
Class: Operate
Parameters: variance 2 / motion 2 / density 3

## Palette
#101418 — page background
#1a2027 — raised surface
#e8ecf1 — primary text
#9aa7b4 — muted text
#3d4756 — border
#7cc4ff — focus ring

## Type
Inter — body, headings — sizes 14 16 20 28, min body 14

## Space
base 4, steps 4 8 12 16 24 32

## Shape
radii 4 8 16, pill declared for badges

## Elevation
outline from border token

## Platform
target: Wayland-first; portal services: none; Linux/Wayland: xdg-desktop-portal (Hyprland); Android: limitation recorded; Windows: limitation recorded; X11-only assumptions: none

## Motion
durations 120 200, easings ease-out, allowed movers: opacity, transform

## Locked
- Hero carries a declared gradient wash — brand moment
- Panels use a declared blur backdrop — depth system

## Rejected
- Light theme — not this surface

## History
- 2026-12-09 — fixture lock
