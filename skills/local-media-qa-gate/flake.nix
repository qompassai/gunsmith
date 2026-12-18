# local-media-qa-gate: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-media-qa-gate: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.ffmpeg # scripts/make_controls.py:43, scripts/make_controls.py:206, scripts/media_qa.py:144
          pkgs.python3 # SKILL.md:57, SKILL.md:81
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-media-qa-gate-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in ffmpeg ffprobe python3; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
