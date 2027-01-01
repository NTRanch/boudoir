{
  description = "Boudoir clothing template: valentina-outfit-red-dress";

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
        description = "Boudoir clothing template: valentina-outfit-red-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "valentina-outfit-red-dress";
        path = "catalogue/templates/valentina-outfit-red-dress.json";
        revision = "8a9612b6d1380ecdb8d66d0220ccd66543ebfb35465881a6872f7268b9923ff1";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-valentina-outfit-red-dress";
        src = ../../templates;
        installPhase = ''
          cp valentina-outfit-red-dress.json $out
        '';
      };
    };
}
