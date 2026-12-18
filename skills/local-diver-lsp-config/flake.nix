# local-diver-lsp-config: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-diver-lsp-config: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bacon # SKILL.md:109
          pkgs.git # SKILL.md:22, SKILL.md:65
          pkgs.lua5_4 # SKILL.md:65, SKILL.md:75
          pkgs.statix # SKILL.md:124
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-diver-lsp-config-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in bacon git luac statix; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
