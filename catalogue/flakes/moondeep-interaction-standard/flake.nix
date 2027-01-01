{
  description = "Boudoir interaction template: moondeep-interaction-standard";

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
        description = "Boudoir interaction template: moondeep-interaction-standard";
        family = "interaction";
        format = "interaction-template/1";
        license = "Apache-2.0";
        name = "moondeep-interaction-standard";
        path = "catalogue/templates/moondeep-interaction-standard.json";
        revision = "5c02f2cf06f3e6fc05303d910b3c574052eaa70ce72ad9cfa50e1c90c3aa3b53";
        source = "MoonDeep Kotama adaptation design lane";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-moondeep-interaction-standard";
        src = ../../templates;
        installPhase = ''
          cp moondeep-interaction-standard.json $out
        '';
      };
    };
}
