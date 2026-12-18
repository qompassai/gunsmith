# local-tiger-style-scala: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-scala: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.jdk # references/TIGER_STYLE_SCALA.md:451
          pkgs.metals # SKILL.md:6
          pkgs.sbt # references/TIGER_STYLE_SCALA.md:456, SKILL.md:6
          pkgs.scala-cli # references/TIGER_STYLE_SCALA.md:452, references/TIGER_STYLE_SCALA.md:454, SKILL.md:6
          pkgs.scalafmt # SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-scala-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in java metals sbt scala-cli scalafmt; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
