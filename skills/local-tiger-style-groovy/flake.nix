# local-tiger-style-groovy: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-groovy: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.groovy # SKILL.md:97, reference-and-arch-gates.md:12, reference-and-arch-gates.md:19
          pkgs.jdk # SKILL.md:6
          pkgs.npm-groovy-lint # reference-and-arch-gates.md:22
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-groovy-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in groovy groovyc java npm-groovy-lint; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
