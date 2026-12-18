# local-tiger-style-gdscript: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-gdscript: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.gdtoolkit_4 # SKILL.md:19
          pkgs.godot_4 # SKILL.md:122, SKILL.md:195, references/toolchain-arch-sources.md:38
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-gdscript-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in gdformat gdlint godot; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
