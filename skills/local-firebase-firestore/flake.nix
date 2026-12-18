# local-firebase-firestore: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-firebase-firestore: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.firebase-tools # references/enterprise/provisioning.md:25, references/enterprise/provisioning.md:38
          pkgs.flutter # references/enterprise/flutter_setup.md:12, references/standard/flutter_setup.md:12
          pkgs.nodejs # SKILL.md:5, SKILL.md:48, SKILL.md:67
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-firebase-firestore-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in firebase flutter npx; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
