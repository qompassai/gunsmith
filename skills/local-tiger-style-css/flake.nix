# local-tiger-style-css: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-css: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.prettier # SKILL.md:6
          pkgs.stylelint # SKILL.md:6
          pkgs.vscode-langservers-extracted # SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-css-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in prettier stylelint vscode-css-language-server; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
