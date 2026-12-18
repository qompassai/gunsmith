# local-rust-outbound-http: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Rust 1.100.1: the pin has stable 1.98.1 (templates/bounded-client/Cargo.toml:5)
{
  description = "local-rust-outbound-http: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # templates/bounded-client/Cargo.toml:1, templates/bounded-client/src/lib.rs:1
          pkgs.gcc # templates/bounded-client/Cargo.toml:1, templates/bounded-client/src/lib.rs:1
          pkgs.rustc # templates/bounded-client/Cargo.toml:1, templates/bounded-client/src/lib.rs:1
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-rust-outbound-http-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cc rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
