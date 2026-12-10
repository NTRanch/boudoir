{
  description = "Boudoir clothing template: yuna-outfit-black-dress";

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
        description = "Boudoir clothing template: yuna-outfit-black-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "yuna-outfit-black-dress";
        path = "catalogue/templates/yuna-outfit-black-dress.json";
        revision = "92dc554b9f5b337695ff1aeb1ec88b546c89493b440af71c1ee1b58ecb3750b6";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-yuna-outfit-black-dress";
        src = ../../templates;
        installPhase = ''
          cp yuna-outfit-black-dress.json $out
        '';
      };
    };
}
