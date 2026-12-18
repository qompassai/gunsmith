# local-tiger-style-cuda: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   nvcc: the CUDA toolkit is unfree (references/TIGER_STYLE_CUDA.md:442)
#
# Variables the skill reads or sets:
#   CUDA_HOME (references/TIGER_STYLE_CUDA.md:108)
#   CUDACXX (references/TIGER_STYLE_CUDA.md:109)
#   CUDARC_CUDA_VERSION (references/TIGER_STYLE_CUDA.md:110)
{
  description = "local-tiger-style-cuda: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.clang-tools # SKILL.md:19
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-cuda-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in clang-format clangd; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
