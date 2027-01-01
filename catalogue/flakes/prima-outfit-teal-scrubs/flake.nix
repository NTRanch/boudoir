{
  description = "Boudoir clothing template: prima-outfit-teal-scrubs";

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
        description = "Boudoir clothing template: prima-outfit-teal-scrubs";
        family = "clothing";
        format = "garment-template/1";
        license = "Apache-2.0";
        name = "prima-outfit-teal-scrubs";
        path = "catalogue/templates/prima-outfit-teal-scrubs.json";
        revision = "a20481c37623bd1b9969bffcf288bf27c502b90c6a6299de8969c63f8db2d094";
        source = "garment-templates programme (Lane A tooling, Lane B catalogue)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-prima-outfit-teal-scrubs";
        src = ../../templates;
        installPhase = ''
          cp prima-outfit-teal-scrubs.json $out
        '';
      };
    };
}
