# local-tiger-style-dockerfile: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   docker: needs the host daemon (references/REFERENCE_AND_LAYOUT.md:69)
{
  description = "local-tiger-style-dockerfile: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.docker-language-server # SKILL.md:19
          pkgs.hadolint # references/REFERENCE_AND_LAYOUT.md:70, references/REFERENCE_AND_LAYOUT.md:103, SKILL.md:19
          pkgs.podman # references/REFERENCE_AND_LAYOUT.md:108, SKILL.md:19
          pkgs.shellcheck # references/REFERENCE_AND_LAYOUT.md:107
          pkgs.trivy # references/REFERENCE_AND_LAYOUT.md:71
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-dockerfile-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in docker-language-server hadolint podman shellcheck trivy; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
