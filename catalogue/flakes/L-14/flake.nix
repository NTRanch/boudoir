{
  description = "Boudoir interaction template: L-14";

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
        description = "Boudoir interaction template: L-14";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-14";
        path = "catalogue/templates/L-14.json";
        revision = "c49375bf65c0059cb99110327b9e02f80a2f665910e13dcef2b06547a928d1e1";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-14";
        src = ../../templates;
        installPhase = ''
          cp L-14.json $out
        '';
      };
    };
}
