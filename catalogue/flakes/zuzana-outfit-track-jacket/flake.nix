{
  description = "Boudoir clothing template: zuzana-outfit-track-jacket";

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
        description = "Boudoir clothing template: zuzana-outfit-track-jacket";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "zuzana-outfit-track-jacket";
        path = "catalogue/templates/zuzana-outfit-track-jacket.json";
        revision = "38f0175b2dddf1f99c082a4de303f50d86b49b4c727742836e8219122fe24ff7";
        source = "E2E-18 second-cast garment templates (garment-templates programme form)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-zuzana-outfit-track-jacket";
        src = ../../templates;
        installPhase = ''
          cp zuzana-outfit-track-jacket.json $out
        '';
      };
    };
}
