{
  description = "Boudoir clothing template: wrenna-outfit-white-dress";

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
        description = "Boudoir clothing template: wrenna-outfit-white-dress";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "wrenna-outfit-white-dress";
        path = "catalogue/templates/wrenna-outfit-white-dress.json";
        revision = "b640c3166e5d5741074eabbb5d25e663009521e623c2361926a207272b0baf6f";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-wrenna-outfit-white-dress";
        src = ../../templates;
        installPhase = ''
          cp wrenna-outfit-white-dress.json $out
        '';
      };
    };
}
