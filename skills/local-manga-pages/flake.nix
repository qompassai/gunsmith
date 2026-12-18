# local-manga-pages: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-manga-pages: the environment this skill runs in";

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
            ps.numpy # pipeline/manga_page.py:41
            ps.pillow # pipeline/manga_page.py:42
          ]))
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-manga-pages-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in python3; do command -v "$tool" || exit 1; done
            python3 -c "import numpy, PIL"
            touch "$out"
          '';
    };
}
