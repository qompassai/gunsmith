# local-video-census: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-video-census: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.ffmpeg # scripts/make_controls.py:70, scripts/make_controls.py:50, scripts/video_census.py:93
          pkgs.python3 # SKILL.md:88, SKILL.md:115
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-video-census-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in ffmpeg ffprobe python3; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
