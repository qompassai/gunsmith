# local-f3d-verdict-render: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   ~/.local/share/pax/f3d-20261206/upstream/bin/f3d: installed on this estate only (SKILL.md:103)
#
# Variables the skill reads or sets:
#   F3D_BIN (scripts/f3d-verdict.sh:24)
#   F3D_RES (scripts/f3d-verdict.sh:25)
{
  description = "local-f3d-verdict-render: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # scripts/f3d-verdict.sh:1
          pkgs.coreutils # scripts/f3d-verdict.sh:26, scripts/f3d-verdict.sh:59, scripts/f3d-verdict.sh:69
          pkgs.f3d # SKILL.md:51, scripts/f3d-verdict.sh:80
          pkgs.nodejs # references/model-viewer.min.js:1
          pkgs.python3 # SKILL.md:194, scripts/f3d-verdict.sh:81
        ];
        F3D_BIN = "${pkgs.f3d}/bin/f3d";
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-f3d-verdict-render-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in basename bash dirname f3d mkdir node python3 rm tr; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
