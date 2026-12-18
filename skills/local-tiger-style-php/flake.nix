# local-tiger-style-php: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   PHPStan 2.3: the pin has 2.2.14 (SKILL.md:6)
#   intelephense: unfree licence, refused by nixpkgs defaults (SKILL.md:6)
{
  description = "local-tiger-style-php: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.php # SKILL.md:6
          pkgs.php84Packages.php-cs-fixer # SKILL.md:6
          pkgs.phpstan # SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-php-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in php php-cs-fixer phpstan; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
