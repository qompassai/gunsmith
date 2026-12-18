# local-engine-capture-traps: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-engine-capture-traps: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # references/bevy-capture-traps.md:94
          pkgs.ffmpeg # references/bevy-capture-traps.md:95, references/godot-capture-traps.md:135
          pkgs.gcc # references/bevy-capture-traps.md:94
          pkgs.godot_4 # references/godot-capture-traps.md:132, references/godot-capture-traps.md:133
          pkgs.rustc # references/bevy-capture-traps.md:94
          (pkgs.python3.withPackages (ps: [
            ps.numpy # scripts/find_loop_frame.py:46, scripts/loop_audio.py:50
            ps.pillow # scripts/find_loop_frame.py:47, scripts/grid_slice.py:42
          ]))
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-engine-capture-traps-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cc ffmpeg godot python3 rustc; do command -v "$tool" || exit 1; done
            python3 -c "import numpy, PIL"
            touch "$out"
          '';
    };
}
