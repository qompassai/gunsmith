---
name: local-wgsl-bevy-shader
description: >-
  Develop a Bevy WGSL shader end-to-end: write the WGSL, validate with
  naga, wire the Rust material, run portability tests, and verify visually.
  Use when creating a new custom shader for a Bevy game or modifying an
  existing one.
metadata:
  content_label: sfw
---


# WGSL Bevy Shader Workflow

## Purpose

Take a Bevy WGSL shader from idea to verified. This is the dev loop;
for style rules see `tiger-style-wgsl`.

## Workflow

### 1. Write the WGSL

- Filetype is `wgsl_bevy` (auto-detected for files with `#import bevy_`).
- Start from the snippet: `frag` (2D material) or `uifrag` (UI material).
- Bind groups: `@group(2)` for `Material2d`, `@group(1)` for `UiMaterial`.
- Uniform structs: 16-byte aligned. Prefer `vec4` over `vec3`.
- Import the right vertex output:
  - 2D: `#import bevy_sprite::mesh2d_vertex_output::VertexOutput`
  - UI: `#import bevy_ui::ui_vertex_output::UiVertexOutput`

### 2. Validate with naga

Bevy `#import` lines are not WGSL — strip them before validation:

```bash
grep -v "^#import" game/assets/shaders/<name>.wgsl > /tmp/check.wgsl
# Inject the Bevy struct definition naga needs:
cat > /tmp/vertex_out.wgsl << 'EOF'
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};
EOF
cat /tmp/vertex_out.wgsl /tmp/check.wgsl > /tmp/full.wgsl
naga /tmp/full.wgsl
```

Must print `Validation successful`. If not, fix the WGSL — do not
proceed.

### 3. Wire the Rust material

In `game/src/shaders.rs` (or equivalent):

```rust
#[derive(AsBindGroup, Debug, Clone)]
pub struct MyMaterial {
    #[uniform(0)]
    pub settings: MySettings,
}

#[derive(Debug, Clone, ShaderType)]
pub struct MySettings {
    pub color: Vec4,  // 16 bytes
    pub time: f32,    // 4 bytes
    pub _pad0: f32,   // 4 bytes
    pub _pad1: f32,   // 4 bytes
    pub _pad2: f32,   // 4 bytes
}  // total 32 bytes

// Asset + TypePath: implement manually (derives don't resolve
// through bevy's re-export). See shaders.rs for the pattern.
impl Material2d for MyMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/my.wgsl".into()
    }
    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend  // or Opaque
    }
}
```

Register: `app.add_plugins(Material2dPlugin::<MyMaterial>::default())`.

Cargo.toml needs: `encase = "0.12"`, `bevy_render = "0.19"`.

### 4. Systems that touch materials

Use `Option<ResMut<Assets<T>>>` so headless tests (which don't
register the material plugins) don't panic on missing resources:

```rust
fn my_system(
    materials: Option<ResMut<Assets<MyMaterial>>>,
) {
    let Some(mut mats) = materials else { return };
    // ...
}
```

### 5. Portability test

Add the shader to `tests/shader_render.rs`:
- Assert the file exists.
- Assert no banned constructs (`f64`, `@compute`, dynamic indexing).

### 6. Visual verification

Naga cannot catch a shader that compiles but looks wrong. Capture
a screenshot on target hardware:
- Menu/background shaders: screenshot the menu.
- Gameplay shaders: screenshot during gameplay.
- Transition shaders: screenshot mid-transition.

## Operating Rules

- **naga before Rust.** Never wire a shader that hasn't validated.
- **Portability is non-negotiable.** GLES3 is the constraint. If a
  shader needs a non-portable construct, it needs a fallback path
  and a backend-specific test plan.
- **Screenshots are required.** A shader without visual verification
  is not done.
- **Keep the uniform alignment.** Rust `ShaderType` struct must match
  WGSL struct field-for-field (order, types, padding).
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
