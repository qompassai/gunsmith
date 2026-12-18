# local-tiger-style-blender: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   /opt/Blender/bin/blender: installed on this estate only (SKILL.md:132)
{
  description = "local-tiger-style-blender: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.blender # SKILL.md:51
          pkgs.python3 # references/TIGER_STYLE_BLENDER.md:328, references/TIGER_STYLE_BLENDER.md:329
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-blender-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in blender python3; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
