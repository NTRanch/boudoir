{
  description = "Boudoir interaction template: III";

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
        description = "Boudoir interaction template: III";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "III";
        path = "catalogue/templates/III.json";
        revision = "b767932181887444061848c6144cfa2a344ba9c282e061dd2a37af8fc2426b57";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-III";
        src = ../../templates;
        installPhase = ''
          cp III.json $out
        '';
      };
    };
}
