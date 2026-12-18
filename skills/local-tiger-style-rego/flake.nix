# local-tiger-style-rego: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-rego: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.open-policy-agent # SKILL.md:61, SKILL.md:62, references/toolchain-bundles-and-operations.md:48
          pkgs.regal # SKILL.md:62, SKILL.md:123
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-rego-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in opa regal; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
