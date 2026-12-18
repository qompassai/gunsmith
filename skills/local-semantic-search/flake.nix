# local-semantic-search: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-semantic-search: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.ripgrep # SKILL.md:104, scripts/validate_index.py:62
          (pkgs.python3.withPackages (ps: [
            ps.numpy # scripts/embedder.py:30, scripts/query_index.py:20
            ps.onnxruntime # scripts/embedder.py:172
          ]))
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-semantic-search-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in python3 rg; do command -v "$tool" || exit 1; done
            python3 -c "import numpy, onnxruntime"
            touch "$out"
          '';
    };
}
