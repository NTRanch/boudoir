# local-boudoir-templates: the programs this skill names, pinned. The comment after each package is the line that names it.
#
# Named by the skill but not supplied here:
#   /opt/boudoir/bin/boudoir: installed on this estate only (SKILL.md:336)
#   ~/workspace/bin/skill-trust.py: installed on this estate only (SKILL.md:327)
{
  description = "local-boudoir-templates: the environment this skill runs in";

  # One nixpkgs revision for every estate skill.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/efdebbee251d09c87c475cbae68acb32e5dee5ec";

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      shell = pkgs.mkShellNoCC {
        packages = [
          pkgs.cargo # SKILL.md:100
          pkgs.gcc # SKILL.md:100
          pkgs.rustc # SKILL.md:100
          pkgs.rustfmt # SKILL.md:100
        ];
      };
    in
    {
      devShells.${system}.default = shell;

      # Fails unless every program above resolves.
      checks.${system}.default =
        pkgs.runCommandLocal "local-boudoir-templates-tools" { inherit (shell) nativeBuildInputs; }
          ''
            for tool in cargo cargo-fmt cc rustc; do command -v "$tool" || exit 1; done
            touch "$out"
          '';
    };
}
