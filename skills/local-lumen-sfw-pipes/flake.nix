# local-lumen-sfw-pipes: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   the lumen server: an estate server, installed on this estate only (SKILL.md)
{
  description = "local-lumen-sfw-pipes: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # SKILL.md:68
          pkgs.gcc # SKILL.md:68
          pkgs.python3 # SKILL.md:46, SKILL.md:49
          pkgs.rustc # SKILL.md:68
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-lumen-sfw-pipes-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cc python3 rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
