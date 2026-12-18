# local-fdroid-publish: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-fdroid-publish: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.aapt # SKILL.md:105
          pkgs.binutils # SKILL.md:108
          pkgs.fdroidserver # SKILL.md:90, SKILL.md:94, SKILL.md:95
          pkgs.python3 # bin/fdroid-publish-check:1
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-fdroid-publish-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in aapt2 fdroid python3 readelf; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
