{
  description = "Boudoir haptics template: valentina-haptic-profile";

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
        description = "Boudoir haptics template: valentina-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "valentina-haptic-profile";
        path = "catalogue/templates/valentina-haptic-profile.json";
        revision = "91c07ee67294f69f49475bc3b42dd14e1e462059c9f61085691690e9e6565eb9";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-valentina-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp valentina-haptic-profile.json $out
        '';
      };
    };
}
