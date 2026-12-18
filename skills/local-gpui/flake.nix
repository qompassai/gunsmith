# local-gpui: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Rust nightly-2026-09-25: the pin has stable 1.98.1 (SKILL.md:85)
{
  description = "local-gpui: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # SKILL.md:156, SKILL.md:160
          pkgs.cargo # SKILL.md:150, SKILL.md:157, SKILL.md:213
          pkgs.gcc # SKILL.md:150, SKILL.md:157, SKILL.md:213
          pkgs.rustc # SKILL.md:150, SKILL.md:157, SKILL.md:213
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-gpui-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in bash cargo cc rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
