{
  description = "Boudoir clothing template: manon-outfit-gloss";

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
        description = "Boudoir clothing template: manon-outfit-gloss";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "manon-outfit-gloss";
        path = "catalogue/templates/manon-outfit-gloss.json";
        revision = "ce01c2ce69c92580953193f19c88ac05230af25578cf97ecb778467c16b1435a";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-manon-outfit-gloss";
        src = ../../templates;
        installPhase = ''
          cp manon-outfit-gloss.json $out
        '';
      };
    };
}
