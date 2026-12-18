# local-wgsl-bevy-shader: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   naga: not packaged in the pinned nixpkgs (SKILL.md:48)
{
  description = "local-wgsl-bevy-shader: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # SKILL.md:39, SKILL.md:47
          pkgs.gnugrep # SKILL.md:37
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-wgsl-bevy-shader-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cat grep; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
