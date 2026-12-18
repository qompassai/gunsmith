# local-groom-cloth-first: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-groom-cloth-first: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.blender # census_render.py:3, cloth_build.py:11, census_render.py:4
          pkgs.python3 # census_render.py:1, cloth_build.py:1
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-groom-cloth-first-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in blender python3; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
