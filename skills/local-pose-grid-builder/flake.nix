# local-pose-grid-builder: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-pose-grid-builder: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          (pkgs.python3.withPackages (ps: [
            ps.numpy # fixtures/make_fixture.py:19, scripts/pose_grid.py:23
            ps.pillow # fixtures/make_fixture.py:20, scripts/pose_grid.py:24
          ]))
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-pose-grid-builder-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in python3; do command -v "$tool" || exit 1; done
            python3 -c "import numpy, PIL"
            touch "$out"
          '';
    };
}
