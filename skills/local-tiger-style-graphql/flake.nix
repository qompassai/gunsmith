# local-tiger-style-graphql: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   graphql-lsp: not packaged in the pinned nixpkgs (SKILL.md:20)
{
  description = "local-tiger-style-graphql: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.nodejs # references/TOOLCHAIN_AND_TESTING.md:17, references/TOOLCHAIN_AND_TESTING.md:24
          pkgs.prettier # references/TOOLCHAIN_AND_TESTING.md:20, SKILL.md:20
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-graphql-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in node npm prettier; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
