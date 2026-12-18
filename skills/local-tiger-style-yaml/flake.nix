# local-tiger-style-yaml: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-yaml: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.actionlint # references/TIGER_STYLE_YAML.md:295
          pkgs.kubeconform # references/TIGER_STYLE_YAML.md:294
          pkgs.yaml-language-server # SKILL.md:6
          pkgs.yamlfmt # SKILL.md:6
          pkgs.yamllint # SKILL.md:48, SKILL.md:122, references/TIGER_STYLE_YAML.md:292
          pkgs.zizmor # references/TIGER_STYLE_YAML.md:296
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-yaml-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in actionlint kubeconform yaml-language-server yamlfmt yamllint zizmor; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
