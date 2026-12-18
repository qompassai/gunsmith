# local-tiger-style-zig: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   Zig 0.17.1: the pin has 0.16.0 (SKILL.md:6)
{
  description = "local-tiger-style-zig: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.lldb # SKILL.md:6
          pkgs.zig # SKILL.md:7, SKILL.md:39, references/TIGER_STYLE_ZIG.md:308
          pkgs.zls # SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-zig-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in lldb-dap zig zls; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
