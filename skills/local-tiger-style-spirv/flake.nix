# local-tiger-style-spirv: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-spirv: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # references/TIGER_STYLE_SPIRV.md:475, references/TIGER_STYLE_SPIRV.md:496
          pkgs.glslang # SKILL.md:55, SKILL.md:76, references/TIGER_STYLE_SPIRV.md:472
          pkgs.gnugrep # references/TIGER_STYLE_SPIRV.md:472
          pkgs.shader-slang # SKILL.md:76
          pkgs.shaderc # SKILL.md:57, SKILL.md:76, SKILL.md:19
          pkgs.spirv-cross # SKILL.md:60, SKILL.md:62, references/TIGER_STYLE_SPIRV.md:491
          pkgs.spirv-tools # SKILL.md:58, SKILL.md:82, SKILL.md:101
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-spirv-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in dirname glslangValidator glslc grep mkdir sha256sum slangc spirv-as spirv-cross spirv-dis spirv-opt spirv-val; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
