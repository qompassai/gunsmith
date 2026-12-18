# local-job-guards: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Variables the skill reads or sets:
#   HEARTBEAT_S (references/guard.sh:11)
#   JOB_DEADLINE (references/guard.sh:66)
#   UNIT_POLL (references/guard.sh:89)
#   QUEUE_ROOT (references/run-queue.sh:22)
#   GLOBAL_STOP (references/run-queue.sh:24)
{
  description = "local-job-guards: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.bash # references/guard.sh:1, references/job-wrapper-template.sh:1
          pkgs.coreutils # SKILL.md:164, references/guard.sh:18, references/guard.sh:64
          pkgs.gawk # references/guard.sh:105, references/guard.sh:106
          pkgs.util-linux # SKILL.md:166
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-job-guards-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in awk bash cat cut date flock md5sum mkdir nice sleep stat tail; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
