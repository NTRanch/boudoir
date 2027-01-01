{
  description = "Boudoir style-template template: style-template";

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
        description = "Boudoir style-template template: style-template";
        family = "style-template";
        format = "style-template/1";
        license = "Apache-2.0";
        name = "style-template";
        path = "catalogue/templates/style-template.json";
        revision = "a7409780798a5b16d547b698bdbd4d6be5917a610d75209214ea896e05c191cf";
        source = "style-templates lane 20261204 (the rev5 keeper-census method of the Desperado restyle, generalised on Owner commission)";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-style-template";
        src = ../../templates;
        installPhase = ''
          cp style-template.json $out
        '';
      };
    };
}
