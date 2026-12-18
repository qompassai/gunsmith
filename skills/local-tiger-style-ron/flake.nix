# local-tiger-style-ron: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-ron: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # references/loader-operations.md:127, references/loader-operations.md:129, SKILL.md:19
          pkgs.gcc # references/loader-operations.md:127, references/loader-operations.md:129, SKILL.md:19
          pkgs.ron-lsp # references/loader-operations.md:128, SKILL.md:19
          pkgs.rustc # references/loader-operations.md:127, references/loader-operations.md:129, SKILL.md:19
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-ron-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cc ron-lsp rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
