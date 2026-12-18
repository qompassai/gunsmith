# local-tiger-style-rust: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-rust: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bacon # SKILL.md:114
          pkgs.cargo # references/TIGER_STYLE_RUST.md:516, references/TIGER_STYLE_RUST.md:517, references/TIGER_STYLE_RUST.md:518
          pkgs.clippy # references/TIGER_STYLE_RUST.md:517
          pkgs.coreutils # SKILL.md:120
          pkgs.gcc # references/TIGER_STYLE_RUST.md:516, references/TIGER_STYLE_RUST.md:517, references/TIGER_STYLE_RUST.md:518
          pkgs.rustc # references/TIGER_STYLE_RUST.md:516, references/TIGER_STYLE_RUST.md:517, references/TIGER_STYLE_RUST.md:518
          pkgs.rustfmt # references/TIGER_STYLE_RUST.md:516
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-rust-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in bacon cargo cargo-clippy cargo-fmt cc head rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
