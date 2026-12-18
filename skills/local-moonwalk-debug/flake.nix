# local-moonwalk-debug: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   ~/workspace/tools/neovim-nightly/bin/nvim: installed on this estate only (SKILL.md:61)
{
  description = "local-moonwalk-debug: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.git # SKILL.md:57, SKILL.md:59
          pkgs.lua5_4 # SKILL.md:62
          pkgs.neovim # SKILL.md:41
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-moonwalk-debug-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in git lua luac nvim; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
