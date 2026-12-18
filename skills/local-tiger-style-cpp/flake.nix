# local-tiger-style-cpp: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-tiger-style-cpp: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.clang-tools # references/TIGER_STYLE_CPP.md:484, SKILL.md:6
          pkgs.coreutils # references/TIGER_STYLE_CPP.md:470
          pkgs.gcc # references/TIGER_STYLE_CPP.md:469, references/TIGER_STYLE_CPP.md:471, SKILL.md:6
          pkgs.lldb # SKILL.md:6
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-tiger-style-cpp-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in c++ clang-format clang-tidy clangd g++ lldb-dap mkdir; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
