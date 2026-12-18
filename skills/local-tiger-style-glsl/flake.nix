# local-tiger-style-glsl: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-glsl: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.clang-tools # references/TIGER_STYLE_GLSL.md:135, SKILL.md:20
          pkgs.glsl_analyzer # references/TIGER_STYLE_GLSL.md:134, SKILL.md:20
          pkgs.glslang # SKILL.md:66, references/TIGER_STYLE_GLSL.md:131, references/TIGER_STYLE_GLSL.md:142
          pkgs.shaderc # SKILL.md:66, references/TIGER_STYLE_GLSL.md:132, references/TIGER_STYLE_GLSL.md:152
          pkgs.spirv-tools # SKILL.md:68, references/TIGER_STYLE_GLSL.md:133, references/TIGER_STYLE_GLSL.md:149
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-glsl-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in clang-format glsl_analyzer glslangValidator glslc spirv-val; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
