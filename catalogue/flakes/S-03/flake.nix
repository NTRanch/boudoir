{
  description = "Boudoir interaction template: S-03";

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
        description = "Boudoir interaction template: S-03";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "S-03";
        path = "catalogue/templates/S-03.json";
        revision = "4ac732c344729225d517c42c6038f5cc19f5c8624241ae8dd365eb25b312ccda";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-S-03";
        src = ../../templates;
        installPhase = ''
          cp S-03.json $out
        '';
      };
    };
}
