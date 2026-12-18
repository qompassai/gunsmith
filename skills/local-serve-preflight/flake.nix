# local-serve-preflight: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Rust nightly-2026-10-30: the pin has stable 1.98.1 (rust-toolchain.toml:2)
{
  description = "local-serve-preflight: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # Cargo.toml:1, src/gate.rs:1, SKILL.md:90
          pkgs.gcc # Cargo.toml:1, src/gate.rs:1, SKILL.md:90
          pkgs.rustc # Cargo.toml:1, src/gate.rs:1, SKILL.md:90
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-serve-preflight-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cc rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
