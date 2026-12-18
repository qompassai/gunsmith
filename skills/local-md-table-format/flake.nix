# local-md-table-format: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-md-table-format: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.python3 # SKILL.md:30, SKILL.md:40
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-md-table-format-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in python3; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
