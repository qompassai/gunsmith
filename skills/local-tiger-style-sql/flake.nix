# local-tiger-style-sql: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-sql: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # references/SOURCES_AND_TOOLCHAIN_NOTES.md:19
          pkgs.gcc # references/SOURCES_AND_TOOLCHAIN_NOTES.md:19
          pkgs.postgres-language-server # SKILL.md:6
          pkgs.postgresql # references/SOURCES_AND_TOOLCHAIN_NOTES.md:28, references/SOURCES_AND_TOOLCHAIN_NOTES.md:29, references/SOURCES_AND_TOOLCHAIN_NOTES.md:30
          pkgs.rustc # references/SOURCES_AND_TOOLCHAIN_NOTES.md:19
          pkgs.sqruff # SKILL.md:101, SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-sql-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cc initdb pg_ctl postgres-language-server psql rustc sqruff; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
