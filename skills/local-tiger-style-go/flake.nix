# local-tiger-style-go: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-go: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.delve # SKILL.md:6
          pkgs.go # SKILL.md:74, SKILL.md:91, SKILL.md:101
          pkgs.gopls # SKILL.md:6
          pkgs.gotools # SKILL.md:6
          pkgs.govulncheck # SKILL.md:89, SKILL.md:101, references/TIGER_STYLE_GO.md:434
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-go-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in dlv go gofmt goimports gopls govulncheck; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
