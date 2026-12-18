# local-lumen: no runtime dependencies. The skill names no program, so this is the minimal shell.
#
# Named by the skill but not supplied here:
#   /opt/lumen/bin/geofunc_probe: installed on this estate only (SKILL.md:39)
#   /opt/lumen/bin/lumen: installed on this estate only (SKILL.md:21)
#   /opt/lumen/bin/lumen-factory: installed on this estate only (SKILL.md:38)
#   /opt/lumen/tools/blender-5.0.1-linux-x64: installed on this estate only (SKILL.md:47)
#   /opt/lumen/tools/geofunc-venv: installed on this estate only (SKILL.md:46)
#   /opt/lumen/tools/lumen-gl-oracle: installed on this estate only (SKILL.md:40)
{
  description = "local-lumen: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [ ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-lumen-tools" { inherit (shell) nativeBuildInputs; }
          ''
            touch "$out"
          '';
    };
}
