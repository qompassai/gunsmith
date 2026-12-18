# local-tiger-style-hcl: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   OpenTofu 1.13: the pin has 1.12.6 (SKILL.md:19)
#   nomad-lsp: not packaged in the pinned nixpkgs (SKILL.md:19)
#   terraform: unfree licence, refused by nixpkgs defaults (references/toolchain-and-sources.md:26)
{
  description = "local-tiger-style-hcl: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.opentofu # references/toolchain-and-sources.md:25, references/toolchain-and-sources.md:32, SKILL.md:19
          pkgs.terraform-ls # SKILL.md:19
          pkgs.tflint # references/toolchain-and-sources.md:29, SKILL.md:19
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-hcl-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in terraform-ls tflint tofu; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
