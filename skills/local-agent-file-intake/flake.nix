# local-agent-file-intake: no runtime dependencies. The skill names no program, so this is the minimal shell.
#
# Named by the skill but not supplied here:
#   /opt/gguf-radar/bin/gguf-radar: installed on this estate only (SKILL.md:115)
#   /opt/model-gate/bin/model_gate.py: installed on this estate only (SKILL.md:119)
{
  description = "local-agent-file-intake: the environment this skill runs in";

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
        pkgs.runCommandLocal "local-agent-file-intake-tools" { inherit (shell) nativeBuildInputs; }
          ''
            touch "$out"
          '';
    };
}
