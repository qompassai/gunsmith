# local-tiger-style-lua: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-lua: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.lua-language-server # references/EXAMPLES.md:641
          pkgs.lua54Packages.luacheck # references/EXAMPLES.md:643
          pkgs.lua5_4 # references/EXAMPLES.md:644
          pkgs.luajit # SKILL.md:23
          pkgs.stylua # references/EXAMPLES.md:642
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-lua-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in lua lua-language-server luacheck luajit stylua; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
