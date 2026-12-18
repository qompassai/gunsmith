# local-scan-wrap: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-scan-wrap: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # scripts/run_recon.sh:1
          pkgs.blender # scripts/bend_gate.py:16, scripts/gt_chamfer.py:13, scripts/gt_chamfer.py:15
          pkgs.coreutils # scripts/run_recon.sh:8, scripts/run_recon.sh:12
          (pkgs.python3.withPackages (ps: [
            ps.numpy # scripts/bend_gate.py:17, scripts/gt_chamfer.py:14, scripts/wrap.py:26
          ]))
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-scan-wrap-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in bash blender date python3; do command -v "$tool" || exit 1; done
            python3 -c "import numpy"
            touch "$out"
          '';
    };
}
