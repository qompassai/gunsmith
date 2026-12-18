# luarocks: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   /opt/hatch/skills/skill-creator/bin/dynamic_credentials.py: installed on this estate only (SKILL.md:16)
{
  description = "luarocks: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.luarocks # SKILL.md:39, SKILL.md:41
          pkgs.neovim # SKILL.md:37
          pkgs.python3 # bin/upload.py:1
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "luarocks-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in luarocks nvim python3; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
