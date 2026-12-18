# local-video-reference-performance-transfer: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   mediapipe: not packaged in the pinned nixpkgs (scripts/extract_v2.py:44)
{
  description = "local-video-reference-performance-transfer: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.blender # scripts/bake_render2.py:36, scripts/bake_render2.py:38
          (pkgs.python3.withPackages (ps: [
            ps.numpy # scripts/assemble_v2.py:19, scripts/bake_compute3.py:23, scripts/bake_render2.py:37
            ps.onnxruntime # scripts/donor_rtmw.py:44
            ps.opencv4 # scripts/donor_rtmw.py:42, scripts/extract_v2.py:34
            ps.scipy # scripts/build_extended_rig.py:20, scripts/finish_v3.py:40
          ]))
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-video-reference-performance-transfer-tools"
          { inherit (shell) nativeBuildInputs; }
          ''
            for tool in blender python3; do command -v "$tool" || exit 1; done
            python3 -c "import numpy, onnxruntime, cv2, scipy"
            touch "$out"
          '';
    };
}
