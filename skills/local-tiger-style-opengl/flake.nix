# local-tiger-style-opengl: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   an OpenGL driver: comes with the host GPU setup (SKILL.md:20)
{
  description = "local-tiger-style-opengl: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.glsl_analyzer # SKILL.md:20
          pkgs.glslang # SKILL.md:20
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-opengl-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in glsl_analyzer glslangValidator; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
