# local-tiger-style-vimdoc: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-vimdoc: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # references/TIGER_STYLE_VIMDOC.md:480, references/TIGER_STYLE_VIMDOC.md:482
          pkgs.gnused # references/TIGER_STYLE_VIMDOC.md:481
          pkgs.neovim # references/TIGER_STYLE_VIMDOC.md:483, SKILL.md:19
          pkgs.vim # SKILL.md:19
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-vimdoc-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cp ls mkdir nvim sed vim; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
