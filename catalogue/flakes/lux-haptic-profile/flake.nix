{
  description = "Boudoir haptics template: lux-haptic-profile";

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
        description = "Boudoir haptics template: lux-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "lux-haptic-profile";
        path = "catalogue/templates/lux-haptic-profile.json";
        revision = "8dc3ceaa96a9822aef0a4d8c8d76e3e37b334d312887fc56017192904b8fcc5a";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-lux-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp lux-haptic-profile.json $out
        '';
      };
    };
}
