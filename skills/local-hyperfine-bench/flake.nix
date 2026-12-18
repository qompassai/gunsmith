# local-hyperfine-bench: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Variables the skill reads or sets:
#   HYPERFINE_BIN (SKILL.md:137)
#   HF_FLAKE (scripts/hf-bench.sh:27)
#   HF_WARMUP (scripts/hf-bench.sh:35)
#   HF_MIN_RUNS (scripts/hf-bench.sh:35)
{
  description = "local-hyperfine-bench: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # scripts/hf-bench.sh:22, scripts/hf-bench.sh:37
          pkgs.hyperfine # SKILL.md:72
        ];
        HYPERFINE_BIN = "${pkgs.hyperfine}/bin/hyperfine";
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-hyperfine-bench-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cat hyperfine mkdir; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
