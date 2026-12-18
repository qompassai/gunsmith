# local-tiger-style-hlsl: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Unity: installed on this estate only (SKILL.md:19)
#   shader-ls: not packaged in the pinned nixpkgs (SKILL.md:208)
{
  description = "local-tiger-style-hlsl: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.clang-tools # SKILL.md:19
          pkgs.directx-shader-compiler # SKILL.md:212, SKILL.md:19
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-hlsl-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in clang-format dxc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
