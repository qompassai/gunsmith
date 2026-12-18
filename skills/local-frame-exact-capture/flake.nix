# local-frame-exact-capture: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-frame-exact-capture: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.blender # SKILL.md:151
          pkgs.nodejs # SKILL.md:65, scripts/frame_capture.mjs:1
          (pkgs.python3.withPackages (ps: [
            ps.pillow # scripts/compare_sheet.py:18
          ]))
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-frame-exact-capture-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in blender node python3; do command -v "$tool" || exit 1; done
            python3 -c "import PIL"
            touch "$out"
          '';
    };
}
