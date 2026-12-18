# local-fathom-dyn-census: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   the fathom server: an estate server, installed on this estate only (SKILL.md)
{
  description = "local-fathom-dyn-census: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.binutils # SKILL.md:114, SKILL.md:115
          pkgs.gdb # SKILL.md:47
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-fathom-dyn-census-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in gdb readelf; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
