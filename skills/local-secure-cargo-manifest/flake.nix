# local-secure-cargo-manifest: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Rust 1.100.1: the pin has stable 1.98.1 (templates/rust-toolchain.toml:2)
{
  description = "local-secure-cargo-manifest: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # SKILL.md:39, SKILL.md:41, SKILL.md:76
          pkgs.cargo-audit # SKILL.md:76
          pkgs.cargo-deny # SKILL.md:76
          pkgs.gcc # SKILL.md:39, SKILL.md:41, SKILL.md:76
          pkgs.python3 # SKILL.md:31, SKILL.md:83, scripts/check_manifest.py:1
          pkgs.rustc # SKILL.md:39, SKILL.md:41, SKILL.md:76
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-secure-cargo-manifest-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cargo-audit cargo-deny cc python3 rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
