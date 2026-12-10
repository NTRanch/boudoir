{
  description = "Boudoir haptics template: zuzana-haptic-profile";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/7a0f122f5090cf4c2ade2a13a0e229d4e19ba71f";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
    in
    {
      metadata = {
        copyrightHolder = "Nice Thoughts Ranch";
        description = "Boudoir haptics template: zuzana-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "zuzana-haptic-profile";
        path = "catalogue/templates/zuzana-haptic-profile.json";
        revision = "f0be7f057edf6a2c3864f417eea524248569da4204e7f6ea0b40506328f0b8a4";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-zuzana-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp zuzana-haptic-profile.json $out
        '';
      };
    };
}
