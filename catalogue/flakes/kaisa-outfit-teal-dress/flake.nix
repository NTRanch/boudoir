{
  description = "Boudoir clothing template: kaisa-outfit-teal-dress";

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
        description = "Boudoir clothing template: kaisa-outfit-teal-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "kaisa-outfit-teal-dress";
        path = "catalogue/templates/kaisa-outfit-teal-dress.json";
        revision = "9a5f461aba15aadd41fe5f016111c961f7aa5c47e7ddbfdfbb54d741538b3ef6";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-kaisa-outfit-teal-dress";
        src = ../../templates;
        installPhase = ''
          cp kaisa-outfit-teal-dress.json $out
        '';
      };
    };
}
