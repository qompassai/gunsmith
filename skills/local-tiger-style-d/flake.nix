# local-tiger-style-d: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-d: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.dfmt # SKILL.md:5
          pkgs.dscanner # SKILL.md:99, SKILL.md:5
          pkgs.dub # SKILL.md:93, SKILL.md:5
          pkgs.ldc # SKILL.md:100, SKILL.md:5
          pkgs.lldb # SKILL.md:5
          pkgs.serve-d # SKILL.md:5
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-d-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in dfmt dscanner dub ldc2 lldb-dap serve-d; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
