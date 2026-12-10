{
  description = "Boudoir clothing template: cordelia-outfit-sundress-cardigan";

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
        description = "Boudoir clothing template: cordelia-outfit-sundress-cardigan";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "cordelia-outfit-sundress-cardigan";
        path = "catalogue/templates/cordelia-outfit-sundress-cardigan.json";
        revision = "ba3f0593044028f977c5e69a7b7deef98f874f94674842326b72c07dae146997";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-cordelia-outfit-sundress-cardigan";
        src = ../../templates;
        installPhase = ''
          cp cordelia-outfit-sundress-cardigan.json $out
        '';
      };
    };
}
