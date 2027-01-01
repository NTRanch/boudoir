{
  description = "Boudoir haptics template: lana-haptic-profile";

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
        description = "Boudoir haptics template: lana-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "lana-haptic-profile";
        path = "catalogue/templates/lana-haptic-profile.json";
        revision = "093b7d510050b331e6f6023031404f7ec386fc126a554deec8dce9452468f3bd";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lana-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp lana-haptic-profile.json $out
        '';
      };
    };
}
