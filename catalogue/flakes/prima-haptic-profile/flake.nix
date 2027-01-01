{
  description = "Boudoir haptics template: prima-haptic-profile";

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
        description = "Boudoir haptics template: prima-haptic-profile";
        family = "haptics";
        format = "haptic-template/1";
        license = "Apache-2.0";
        name = "prima-haptic-profile";
        path = "catalogue/templates/prima-haptic-profile.json";
        revision = "b0c883a4aadc54f31b5ebe870bdd868af70798a4638edbf0936ebc19652ce179";
        source = "openble-ache alignment G2 — character-profile enrolment (ache repo examples/characters)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-prima-haptic-profile";
        src = ../../templates;
        installPhase = ''
          cp prima-haptic-profile.json $out
        '';
      };
    };
}
