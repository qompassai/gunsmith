# local-tiger-style-ffmpeg: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-ffmpeg: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # references/scripts/reframe.sh:1
          pkgs.coreutils # SKILL.md:57, references/REFERENCE_CONVERTER.md:42, references/scripts/reframe.sh:191
          pkgs.ffmpeg # SKILL.md:57, SKILL.md:102, SKILL.md:60
          pkgs.findutils # references/REFERENCE_CONVERTER.md:63
          pkgs.gawk # references/REFERENCE_CONVERTER.md:49, references/scripts/reframe.sh:106
          pkgs.gnugrep # references/scripts/reframe.sh:137, references/scripts/reframe.sh:141
          pkgs.python3 # references/scripts/delivery-check.py:1
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-ffmpeg-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in awk bash ffmpeg ffprobe find grep head mkdir mktemp mv python3 readlink rm sha256sum wc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
