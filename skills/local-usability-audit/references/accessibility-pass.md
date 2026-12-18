# Accessibility pass

Work in this order; each step names its evidence kind.

1. **Inspect the implementation** (source). Native semantic elements
   / native controls first; landmarks and headings carry structure;
   labels, descriptions, and validation are programmatically
   connected, not just visually adjacent.
2. **Keyboard operation** (drive it). Logical order, visible focus,
   activation works, Escape dismisses, focus returns after dialogs,
   no traps, sticky elements never cover the focused control.
3. **Names, roles, state** (source + AT where available). Every
   interactive control has an accessible name; custom widgets expose
   the role, value, and state their pattern requires; no ARIA that
   fights native semantics.
4. **Text and contrast** (computed). Ratios computed from the actual
   token values for each text/background and control-boundary pair,
   checked against WCAG AA for the text's size. Meaning never rides
   on colour alone. Report the pairs and the numbers.
5. **Forms and feedback** (drive it). Persistent labels, instructions
   before the field, errors associated with the field and announced,
   correction guidance, input preserved after failure.
6. **Responsive and input modes** (rendered, narrow + wide + zoom).
   Clipped content, horizontal scroll, overlapping controls, hover-
   only information, targets too small or crowded, gestures without
   alternatives.
7. **Motion and media.** Reduced-motion path exists and preserves
   the task (mechanics per the estate motion gates); meaningful
   media has text alternatives; decorative media adds no redundant
   announcements; no disruptive autoplay.
8. **Portal-mediated services** (drive it). On Linux/Wayland —
   Hyprland is the named target — file chooser, sharing, and
   notification flows open through `xdg-desktop-portal`; focus,
   naming, cancellation, denial, and return to the invoking surface
   remain correct. An X11-only path or a portal dialog that strands
   keyboard/AT users is a finding. Intended Android/Windows builds
   are checked for the same service outcomes through their adapters.
9. **Verify in layers, report the layers.** Automated scan →
   manual keyboard/semantics → assistive technology when the risk
   justifies it. The report names the tools, scope, conditions, and
   untested areas. Automated tools cannot prove conformance, and
   the report never implies they did.
