{
  description = "Boudoir interaction template: L-11";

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
        description = "Boudoir interaction template: L-11";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-11";
        path = "catalogue/templates/L-11.json";
        revision = "d1e5c5784cef23b3823e4d1657a2d34a4685c90303a7252a2d17428251f50d55";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-11";
        src = ../../templates;
        installPhase = ''
          cp L-11.json $out
        '';
      };
    };
}
