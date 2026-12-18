# local-midi-generation: the programs this skill names, pinned. The comment after each package is the line that names it.
{
  description = "local-midi-generation: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.fluidsynth # SKILL.md:63, vendor/midi-generation/skills/convert_to_wav.py:72, vendor/midi-generation/skills/convert_to_wav.py:104
          pkgs.python3Packages.pip # vendor/midi-generation/README.md:71, vendor/midi-generation/README.md:77
          pkgs.uv # SKILL.md:55
          (pkgs.python3.withPackages (ps: [
            ps.midiutil # vendor/midi-generation/skills/generate_midi.py:15
          ]))
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-midi-generation-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in fluidsynth pip python3 uv; do command -v "$tool" || exit 1; done
            python3 -c "import midiutil"
            touch "$out"
          '';
    };
}
