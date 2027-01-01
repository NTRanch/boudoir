{
  description = "Boudoir interaction template: P.I";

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
        description = "Boudoir interaction template: P.I";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "P.I";
        path = "catalogue/templates/P.I.json";
        revision = "1e80f83d0ca1b64033e669054e09efd7ba2d9ec9d61ef55f26305e2b0a2aec85";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-P.I";
        src = ../../templates;
        installPhase = ''
          cp P.I.json $out
        '';
      };
    };
}
