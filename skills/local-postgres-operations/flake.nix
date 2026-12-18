# local-postgres-operations: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-postgres-operations: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # SKILL.md:26, tests/test_operations.py:21, scripts/restore_drill.sh:1
          pkgs.coreutils # scripts/restore_drill.sh:11, scripts/restore_drill.sh:19, scripts/restore_drill.sh:12
          pkgs.postgresql # SKILL.md:41, scripts/restore_drill.sh:26, scripts/restore_drill.sh:41
          pkgs.python3 # SKILL.md:86, tests/test_operations.py:1
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-postgres-operations-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in bash cat initdb ls mkdir pg_basebackup pg_ctl pg_verifybackup psql python3 sleep touch; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
