# local-lumen-sprite-to-3d: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-lumen-sprite-to-3d: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.git # SKILL.md:265
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-lumen-sprite-to-3d-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in git; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
