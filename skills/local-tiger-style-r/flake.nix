# local-tiger-style-r: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-r: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.R # SKILL.md:34, SKILL.md:51, references/toolchain-packages-and-sources.md:39
          pkgs.air-formatter # SKILL.md:52, SKILL.md:95, references/toolchain-packages-and-sources.md:40
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-r-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in R Rscript air; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
