# local-mesh-trial-repair-qa: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Rust nightly-2026-10-30: the pin has stable 1.98.1 (SKILL.md:144)
{
  description = "local-mesh-trial-repair-qa: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # SKILL.md:144, tools/mesh3mf/Cargo.toml:1, tools/mesh3mf/README.md:45
          pkgs.clippy # tools/mesh3mf/README.md:46
          pkgs.gcc # SKILL.md:144, tools/mesh3mf/Cargo.toml:1, tools/mesh3mf/README.md:45
          pkgs.python3 # SKILL.md:114, SKILL.md:115
          pkgs.rustc # SKILL.md:144, tools/mesh3mf/Cargo.toml:1, tools/mesh3mf/README.md:45
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-mesh-trial-repair-qa-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cargo-clippy cc python3 rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
