# local-tiger-style-cmake: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-cmake: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cmake # references/reference-project.md:209, references/reference-project.md:210, references/reference-project.md:266
          pkgs.cmake-format # SKILL.md:46, SKILL.md:122, references/reference-project.md:262
          pkgs.gersemi # SKILL.md:6
          pkgs.neocmakelsp # references/reference-project.md:261, SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-cmake-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cmake cmake-format ctest gersemi neocmakelsp; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
