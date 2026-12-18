# local-tiger-style-java: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-java: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.google-java-format # SKILL.md:6
          pkgs.jdk # SKILL.md:36, references/toolchain-and-layout.md:14, references/toolchain-and-layout.md:19
          pkgs.jdt-language-server # SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-java-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in google-java-format java javac jdtls; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
