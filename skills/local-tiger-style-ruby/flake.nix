# local-tiger-style-ruby: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-ruby: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.rubocop # SKILL.md:6
          pkgs.ruby # references/toolchain-layout-sources.md:39, references/toolchain-layout-sources.md:40, SKILL.md:6
          pkgs.ruby-lsp # SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-ruby-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in rubocop ruby ruby-lsp; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
