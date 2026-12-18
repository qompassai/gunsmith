# local-tiger-style-wgsl: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   naga: not packaged in the pinned nixpkgs (SKILL.md:27)
{
  description = "local-tiger-style-wgsl: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.gnugrep # SKILL.md:27, references/TIGER_STYLE_WGSL.md:109
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-wgsl-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in grep; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
