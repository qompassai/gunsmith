# local-primo-dispatch: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-primo-dispatch: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # SKILL.md:54
          pkgs.cargo # SKILL.md:97
          pkgs.clippy # SKILL.md:97
          pkgs.gcc # SKILL.md:97
          pkgs.ruff # SKILL.md:96, SKILL.md:98
          pkgs.rustc # SKILL.md:97
          pkgs.rustfmt # SKILL.md:96
          pkgs.shellcheck # SKILL.md:97
          pkgs.shfmt # SKILL.md:96
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-primo-dispatch-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in bash cargo cargo-clippy cc ruff rustc rustfmt shellcheck shfmt; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
