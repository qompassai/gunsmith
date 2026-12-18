# local-tiger-style-unreal: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   /opt/Unreal: installed on this estate only (SKILL.md:31)
#   /opt/Unreal/Engine: installed on this estate only (SKILL.md:54)
#   /opt/Unreal/Engine/Binaries/Linux/UnrealEditor-Cmd: installed on this estate only (SKILL.md:201)
#   /opt/Unreal/Engine/Build/BatchFiles/RunUAT.sh: installed on this estate only (SKILL.md:208)
#   /opt/Unreal/Engine/Build/Build.version: installed on this estate only (SKILL.md:64)
{
  description = "local-tiger-style-unreal: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # SKILL.md:81, SKILL.md:197
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-unreal-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cat timeout; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
