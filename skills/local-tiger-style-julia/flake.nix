# local-tiger-style-julia: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   jlfmt: not packaged in the pinned nixpkgs (SKILL.md:6)
{
  description = "local-tiger-style-julia: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # references/TOOLCHAIN_NOTEBOOKS_SOURCES.md:44
          pkgs.julia # references/TOOLCHAIN_NOTEBOOKS_SOURCES.md:48, references/TOOLCHAIN_NOTEBOOKS_SOURCES.md:50, SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-julia-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in bash julia; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
