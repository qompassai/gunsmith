# local-tiger-style-triton: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   PyTorch with Triton and an NVIDIA GPU: comes with the host GPU setup (SKILL.md:18)
#   nvidia-smi: comes with the host GPU driver (SKILL.md:55)
{
  description = "local-tiger-style-triton: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.python3Packages.debugpy # SKILL.md:18
          pkgs.ruff # SKILL.md:18
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-triton-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in debugpy ruff; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
