# local-improve-ui-motion: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-improve-ui-motion: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # SKILL.md:177
          pkgs.git # SKILL.md:246
          pkgs.ripgrep # SKILL.md:172, SKILL.md:173
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-improve-ui-motion-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in git rg sort uniq; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
