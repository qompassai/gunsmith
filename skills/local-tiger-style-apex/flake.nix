# local-tiger-style-apex: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   apexfmt: not packaged in the pinned nixpkgs (references/TIGER_STYLE_APEX.md:347)
#   sf: not packaged in the pinned nixpkgs (references/TIGER_STYLE_APEX.md:348)
{
  description = "local-tiger-style-apex: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.jdk # SKILL.md:19
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-apex-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in java; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
