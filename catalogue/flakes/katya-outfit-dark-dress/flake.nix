{
  description = "Boudoir clothing template: katya-outfit-dark-dress";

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
        description = "Boudoir clothing template: katya-outfit-dark-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "katya-outfit-dark-dress";
        path = "catalogue/templates/katya-outfit-dark-dress.json";
        revision = "2ead2261eef553470bbd5f8b9b024a7834eb6614b070a0684149790d906140a4";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-katya-outfit-dark-dress";
        src = ../../templates;
        installPhase = ''
          cp katya-outfit-dark-dress.json $out
        '';
      };
    };
}
