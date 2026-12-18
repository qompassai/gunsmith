# Contract schema

One JSON object per screen (a flow is an array of screens plus its
entry/exit map). Field rules:

```json
{
  "screen": "settings-account",
  "surface_lock": "path-or-name of the DESIGN.md lock",
  "input": {"kind": "brief|screenshot|port", "source": "<ref>"},
  "regions": [
    {"name": "header", "role": "navigation",
     "components": ["<catalogue name or 'new'>"],
     "anatomy": "header-bar { back-btn + title } + [overflow-menu]"}
  ],
  "token_bindings": [
    {"target": "header", "color": "surface-raised",
     "spacing": "space-md", "type": "title-lg"}
  ],
  "platform_services": [
    {"service": "file-chooser|share|notifications|none",
     "contract": "<platform-neutral behaviour>",
     "linux_wayland": "xdg-desktop-portal (Hyprland)",
     "android": "<native adapter or limitation + fallback>",
     "windows": "<native adapter or limitation + fallback>"}
  ],
  "visual_delta": [
    {"target": "primary-button", "property": "background",
     "from": "<current>", "to": "<input>", "action": "fix|add|update"}
  ],
  "states": ["<see state-matrix.md>"]
}
```

Binding rules:

| Category | Bind | Never |
|---|---|---|
| Colors | semantic tokens (`surface-raised`, `text-muted`) | raw palette values, hex in the contract |
| Spacing | scale tokens from the lock | loose px values |
| Type | role tokens (`title-lg`, `body-md`) | family/size literals |
| Motion | lock's named allowances | durations invented per screen |

Anatomy strings describe observed structure only. If the input does
not show a component's interior, the anatomy field says `unobserved`
rather than guessing.

`platform_services` is present for every screen, with `none` stated
explicitly when a screen invokes no OS-provided service. The
contract names behaviour and outcomes; adapters name the platform
mechanism. Linux/Wayland adapters use `xdg-desktop-portal`, not an
X11-only path.
