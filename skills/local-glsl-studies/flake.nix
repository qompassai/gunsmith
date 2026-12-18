# local-glsl-studies: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-glsl-studies: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.clang-tools # SKILL.md:21
          pkgs.glsl_analyzer # SKILL.md:21
          pkgs.glslang # SKILL.md:21
          pkgs.shaderc # SKILL.md:21
          pkgs.spirv-tools # SKILL.md:21
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-glsl-studies-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in clang-format glsl_analyzer glslangValidator glslc spirv-val; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
