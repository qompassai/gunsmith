# local-tiger-style-aseprite: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   aseprite: unfree licence, refused by nixpkgs defaults (SKILL.md:30)
{
  description = "local-tiger-style-aseprite: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # references/TIGER_STYLE_ASEPRITE.md:272, references/TIGER_STYLE_ASEPRITE.md:290, references/TIGER_STYLE_ASEPRITE.md:273
          pkgs.file # references/TIGER_STYLE_ASEPRITE.md:294
          pkgs.gnugrep # references/TIGER_STYLE_ASEPRITE.md:304
          pkgs.jq # references/TIGER_STYLE_ASEPRITE.md:295
          pkgs.libresprite # SKILL.md:266, SKILL.md:287
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-aseprite-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in file grep jq libresprite mkdir mktemp od sha256sum; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
