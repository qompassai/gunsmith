# local-skill-search: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Rust nightly-2026-10-30: the pin has stable 1.98.1 (rust-toolchain.toml:2)
#   sf: not packaged in the pinned nixpkgs (catalog/sfw/heads/local-sf-code-analyzer.md:22)
{
  description = "local-skill-search: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # Cargo.toml:1, src/gates.rs:1, SKILL.md:61
          pkgs.gcc # Cargo.toml:1, src/gates.rs:1, SKILL.md:61
          pkgs.nodejs # catalog/sfw/heads/firebase-basics.md:103, catalog/sfw/heads/firebase-basics.md:109
          pkgs.python3 # catalog/sfw/heads/local-public-apis-leads.md:22, catalog/sfw/heads/local-public-apis-leads.md:23
          pkgs.rustc # Cargo.toml:1, src/gates.rs:1, SKILL.md:61
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-skill-search-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cc npx python3 rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
