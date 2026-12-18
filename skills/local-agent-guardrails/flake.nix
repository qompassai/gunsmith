# local-agent-guardrails: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Variables the skill reads or sets:
#   AGENT_GUARD_TAINT (references/guard_check.py:221)
#   AGENT_GUARD_TAINT_FILE (references/guard_check.py:231)
#   AGENT_GUARD_PATTERNS (references/guard_check.py:275)
#   AGENT_GUARD_PATTERNS_TAINTED (references/guard_check.py:288)
{
  description = "local-agent-guardrails: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.coreutils # SKILL.md:119
          pkgs.jq # SKILL.md:24
          pkgs.python3 # SKILL.md:118, references/guard_check.py:1, references/test_guard.py:1
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-agent-guardrails-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in base64 jq python3; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
