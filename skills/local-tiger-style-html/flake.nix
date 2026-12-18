# local-tiger-style-html: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   html-validate: not packaged in the pinned nixpkgs (references/testing-and-toolchain.md:35)
{
  description = "local-tiger-style-html: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.htmlhint # references/testing-and-toolchain.md:34
          pkgs.jdk # references/testing-and-toolchain.md:27
          pkgs.pnpm # references/testing-and-toolchain.md:24
          pkgs.superhtml # SKILL.md:138, references/testing-and-toolchain.md:30, references/testing-and-toolchain.md:31
          pkgs.validator-nu # SKILL.md:19
          pkgs.vscode-langservers-extracted # SKILL.md:19
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-html-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in htmlhint java pnpm superhtml vnu vscode-html-language-server; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
