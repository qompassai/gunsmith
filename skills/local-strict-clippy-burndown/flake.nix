# local-strict-clippy-burndown: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Rust nightly-2026-09-25: the pin has stable 1.98.1 (SKILL.md:151)
{
  description = "local-strict-clippy-burndown: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # SKILL.md:15, SKILL.md:33, SKILL.md:55
          pkgs.clippy # SKILL.md:15, SKILL.md:55, SKILL.md:45
          pkgs.coreutils # SKILL.md:44
          pkgs.gcc # SKILL.md:15, SKILL.md:33, SKILL.md:55
          pkgs.git # SKILL.md:44
          pkgs.gnugrep # SKILL.md:80, SKILL.md:82
          pkgs.python3 # SKILL.md:67, scripts/clippy_tracker.py:1
          pkgs.rustc # SKILL.md:15, SKILL.md:33, SKILL.md:55
          pkgs.rustfmt # SKILL.md:35
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-strict-clippy-burndown-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cargo-clippy cargo-fmt cc git grep python3 rustc touch; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
