# local-firebase-basics: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   claude: signed-in host program (references/refresh/claude.md:11)
#   flutterfire: not packaged in the pinned nixpkgs (references/flutter_setup.md:57)
#   gemini: signed-in host program (references/refresh/gemini-cli.md:10)
#   nvm: not packaged in the pinned nixpkgs (references/local-env-setup.md:36)
{
  description = "local-firebase-basics: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # references/refresh/android_studio.md:19
          pkgs.firebase-tools # SKILL.md:4, SKILL.md:32
          pkgs.flutter # references/flutter_setup.md:43, references/flutter_setup.md:76
          pkgs.nodejs # SKILL.md:26, SKILL.md:28, SKILL.md:102
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-firebase-basics-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in firebase flutter ls node npm npx; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
