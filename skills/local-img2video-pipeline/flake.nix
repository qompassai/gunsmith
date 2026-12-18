# local-img2video-pipeline: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-img2video-pipeline: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.pass # bin/i2v_common.py:75
          (pkgs.python3.withPackages (ps: [
            ps.diffusers # bin/local_i2v.py:85, bin/local_i2v.py:86
            ps.requests # bin/i2v_common.py:28
            ps.torch # bin/local_i2v.py:84
          ]))
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-img2video-pipeline-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in pass python3; do command -v "$tool" || exit 1; done
            python3 -c "import diffusers, requests, torch"
            touch "$out"
          '';
    };
}
