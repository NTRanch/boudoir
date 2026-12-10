{
  description = "Boudoir clothing template: manon-outfit-training";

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
        description = "Boudoir clothing template: manon-outfit-training";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "manon-outfit-training";
        path = "catalogue/templates/manon-outfit-training.json";
        revision = "c703e1c055b7e74ca8882308694aff1ec83e9bdbba9f1e9a4f8dc2d762fc8397";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-manon-outfit-training";
        src = ../../templates;
        installPhase = ''
          cp manon-outfit-training.json $out
        '';
      };
    };
}
