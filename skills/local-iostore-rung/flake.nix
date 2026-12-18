# local-iostore-rung: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-iostore-rung: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # SKILL.md:117, SKILL.md:118
          pkgs.gcc # SKILL.md:117, SKILL.md:118
          pkgs.rustc # SKILL.md:117, SKILL.md:118
          pkgs.rustfmt # SKILL.md:118
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-iostore-rung-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cargo-fmt cc rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
