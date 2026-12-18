# local-tiger-style-fish: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-fish: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.fish # SKILL.md:74, SKILL.md:107, SKILL.md:124
          pkgs.fish-lsp # SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-fish-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in fish fish-lsp fish_indent; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
