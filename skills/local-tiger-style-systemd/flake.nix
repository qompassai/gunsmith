# local-tiger-style-systemd: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-systemd: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # references/TESTING_AND_REFERENCE_UNITS.md:36
          pkgs.man # SKILL.md:38
          pkgs.systemd # SKILL.md:36, SKILL.md:98, SKILL.md:59
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-systemd-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in install journalctl man systemctl systemd-analyze; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
