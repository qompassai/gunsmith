# local-chunked-transcription: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   OpenChatCut's whisper-cli: a bundled binary and its model, on this estate only (SKILL.md)
{
  description = "local-chunked-transcription: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.ffmpeg # SKILL.md:119
          pkgs.python3 # scripts/loop_census.py:1
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-chunked-transcription-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in ffprobe python3; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
