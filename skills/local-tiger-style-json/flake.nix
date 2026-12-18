# local-tiger-style-json: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   validate-json: not packaged in the pinned nixpkgs (references/TOOLCHAIN_AND_TESTING.md:44)
{
  description = "local-tiger-style-json: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.jq # SKILL.md:83, references/TOOLCHAIN_AND_TESTING.md:13, references/TOOLCHAIN_AND_TESTING.md:40
          pkgs.nodejs # references/TOOLCHAIN_AND_TESTING.md:16
          pkgs.vscode-langservers-extracted # SKILL.md:20
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-json-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in jq npm vscode-json-language-server; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
