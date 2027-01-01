{
  description = "Boudoir clothing template: cordelia-outfit-scale-dress";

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
        description = "Boudoir clothing template: cordelia-outfit-scale-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "cordelia-outfit-scale-dress";
        path = "catalogue/templates/cordelia-outfit-scale-dress.json";
        revision = "91a3143f586596f385262113eec1de7823c221fa1c328e18b0420d4386a9d1d4";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-cordelia-outfit-scale-dress";
        src = ../../templates;
        installPhase = ''
          cp cordelia-outfit-scale-dress.json $out
        '';
      };
    };
}
