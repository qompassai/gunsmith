# local-tiger-style-swift: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Swift 6.2: the pin has 5.10.1 (SKILL.md:19)
{
  description = "local-tiger-style-swift: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShell {
        packages = [
          pkgs.sourcekit-lsp # SKILL.md:19
          pkgs.swift # SKILL.md:61, SKILL.md:62, references/TOOLCHAIN_LAYOUT_SOURCES.md:28
          pkgs.swift-format # references/TOOLCHAIN_LAYOUT_SOURCES.md:31, SKILL.md:19
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandCC "local-tiger-style-swift-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in sourcekit-lsp swift swift-format; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
