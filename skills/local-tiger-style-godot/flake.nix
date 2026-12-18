# local-tiger-style-godot: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-godot: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # references/godot-owner-use.md:69, references/godot-owner-use.md:78, references/godot-owner-use.md:77
          pkgs.gnugrep # references/godot-owner-use.md:70
          pkgs.godot_4 # SKILL.md:32, SKILL.md:55, references/godot-cli.md:68
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-godot-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cat godot grep ls; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
