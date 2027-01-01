{
  description = "Boudoir clothing template: zuzana-outfit-plum-dress";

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
        description = "Boudoir clothing template: zuzana-outfit-plum-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "zuzana-outfit-plum-dress";
        path = "catalogue/templates/zuzana-outfit-plum-dress.json";
        revision = "af8ee0ff54187475e4133b1762af0fdc5aacee63382aed8c6d8903a889fe661b";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-zuzana-outfit-plum-dress";
        src = ../../templates;
        installPhase = ''
          cp zuzana-outfit-plum-dress.json $out
        '';
      };
    };
}
