# local-tiger-style-bash: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-bash: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # SKILL.md:63, SKILL.md:120
          pkgs.bash-language-server # SKILL.md:6
          pkgs.bashdb # SKILL.md:6
          pkgs.bats # SKILL.md:6
          pkgs.coreutils # SKILL.md:78, SKILL.md:82, SKILL.md:84
          pkgs.findutils # SKILL.md:80
          pkgs.gnutar # references/TIGER_STYLE_BASH.md:471
          pkgs.shellcheck # SKILL.md:101, SKILL.md:113, SKILL.md:6
          pkgs.shfmt # SKILL.md:96, SKILL.md:113, SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-bash-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in basename bash bash-language-server bashdb bats find head mkdir mktemp mv rm sha256sum shellcheck shfmt stat tar; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
