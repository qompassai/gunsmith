# local-ontrack-publish: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   sdkmanager: not packaged in the pinned nixpkgs (SKILL.md:81)
{
  description = "local-ontrack-publish: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.aapt # SKILL.md:98
          pkgs.bash # SKILL.md:82
          pkgs.binutils # SKILL.md:103
          pkgs.bundletool # SKILL.md:98
          pkgs.fdroidserver # SKILL.md:93
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-ontrack-publish-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in aapt2 bash bundletool fdroid readelf; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
