# local-rose-nvim: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-rose-nvim: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.git # SKILL.md:48, SKILL.md:94
          pkgs.gnumake # SKILL.md:92
          pkgs.lua-language-server # SKILL.md:91
          pkgs.neovim # SKILL.md:91
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-rose-nvim-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in git lua-language-server make nvim; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
