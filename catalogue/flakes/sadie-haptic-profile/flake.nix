{
  description = "Boudoir haptics template: sadie-haptic-profile";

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
        description = "Boudoir haptics template: sadie-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "sadie-haptic-profile";
        path = "catalogue/templates/sadie-haptic-profile.json";
        revision = "2edfeddf859800841f1cff1d3bff8b604922b7565534262b51eaf29ee460d83d";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-sadie-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp sadie-haptic-profile.json $out
        '';
      };
    };
}
