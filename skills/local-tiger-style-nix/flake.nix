# local-tiger-style-nix: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-nix: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.deadnix # SKILL.md:49, references/TIGER_STYLE_NIX.md:450
          pkgs.nil # SKILL.md:6
          pkgs.nix # SKILL.md:50, references/TIGER_STYLE_NIX.md:445, references/TIGER_STYLE_NIX.md:452
          pkgs.nixd # SKILL.md:6
          pkgs.nixfmt # SKILL.md:49, references/TIGER_STYLE_NIX.md:448, SKILL.md:6
          pkgs.statix # SKILL.md:49, references/TIGER_STYLE_NIX.md:449
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-nix-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in deadnix nil nix nix-instantiate nixd nixfmt statix; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
