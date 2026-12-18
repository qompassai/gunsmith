# local-tiger-style-kotlin: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-kotlin: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.jdk # references/reference-module.md:133
          pkgs.kotlin # references/reference-module.md:132
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-kotlin-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in java kotlinc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
