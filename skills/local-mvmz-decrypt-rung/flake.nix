# local-mvmz-decrypt-rung: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-mvmz-decrypt-rung: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # SKILL.md:113, SKILL.md:120
          pkgs.gcc # SKILL.md:113, SKILL.md:120
          pkgs.git # SKILL.md:122, SKILL.md:151
          pkgs.rustc # SKILL.md:113, SKILL.md:120
          pkgs.rustfmt # SKILL.md:120
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-mvmz-decrypt-rung-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cargo-fmt cc git rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
