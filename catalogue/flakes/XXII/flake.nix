{
  description = "Boudoir interaction template: XXII";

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
        description = "Boudoir interaction template: XXII";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XXII";
        path = "catalogue/templates/XXII.json";
        revision = "a9f2dcb4a3c50727e5bfa207c81c539b430e035038e5d9c207369d335216a930";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XXII";
        src = ../../templates;
        installPhase = ''
          cp XXII.json $out
        '';
      };
    };
}
