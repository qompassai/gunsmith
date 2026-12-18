# local-verified-move: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   ~/workspace/bin/skill-trust.py: installed on this estate only (SKILL.md:152)
{
  description = "local-verified-move: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # SKILL.md:57
          pkgs.rsync # SKILL.md:57
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-verified-move-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cp rsync; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
