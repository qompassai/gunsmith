# local-firebase-ai-logic-basics: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   xcodebuild: macOS only (references/ios_setup.md:156)
{
  description = "local-firebase-ai-logic-basics: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.nodejs # SKILL.md:56, SKILL.md:95, SKILL.md:75
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-firebase-ai-logic-basics-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in npm npx; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
