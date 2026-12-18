# local-tiger-style-astro: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-astro: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.astro-language-server # SKILL.md:19
          pkgs.nodejs # references/TIGER_STYLE_ASTRO.md:626, references/TIGER_STYLE_ASTRO.md:638, references/TIGER_STYLE_ASTRO.md:639
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-astro-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in astro-ls node npm npx; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
