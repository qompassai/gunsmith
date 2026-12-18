# local-readonly-db-role: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-readonly-db-role: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # references/verify_live.sh:1
          pkgs.pass # SKILL.md:63, references/verify_live.sh:63, references/verify_live.sh:65
          pkgs.postgresql # references/verify_live.sh:62, references/verify_live.sh:78
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-readonly-db-role-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in bash pass psql; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
