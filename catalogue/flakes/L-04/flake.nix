{
  description = "Boudoir interaction template: L-04";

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
        description = "Boudoir interaction template: L-04";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-04";
        path = "catalogue/templates/L-04.json";
        revision = "4fab664a696c7871f7e178b1c50b588a1bfbd8c9e0d479a3cea3b41f95a62995";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-04";
        src = ../../templates;
        installPhase = ''
          cp L-04.json $out
        '';
      };
    };
}
