{
  description = "Boudoir interaction template: S-05";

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
        description = "Boudoir interaction template: S-05";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "S-05";
        path = "catalogue/templates/S-05.json";
        revision = "ca00aad827f4f87dca50c2b471e950268fe64ea1f2503fba8094da17904842a9";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-S-05";
        src = ../../templates;
        installPhase = ''
          cp S-05.json $out
        '';
      };
    };
}
