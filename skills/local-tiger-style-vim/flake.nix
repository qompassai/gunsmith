# local-tiger-style-vim: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-vim: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # references/TOOLCHAIN_PROBES_AND_SOURCES.md:45
          pkgs.vim # SKILL.md:52, SKILL.md:108, references/TOOLCHAIN_PROBES_AND_SOURCES.md:44
          pkgs.vim-language-server # SKILL.md:6
          pkgs.vim-vint # SKILL.md:52, SKILL.md:112, references/TOOLCHAIN_PROBES_AND_SOURCES.md:46
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-vim-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in head vim vim-language-server vint; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
