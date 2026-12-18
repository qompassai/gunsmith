# local-tiger-style-just: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-just: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # references/TESTING_AND_REVIEW.md:14
          pkgs.coreutils # SKILL.md:80
          pkgs.just # SKILL.md:4, SKILL.md:7, references/TESTING_AND_REVIEW.md:15
          pkgs.just-lsp # SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-just-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in bash just just-lsp rm; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
