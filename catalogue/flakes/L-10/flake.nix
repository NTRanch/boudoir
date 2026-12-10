{
  description = "Boudoir interaction template: L-10";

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
        description = "Boudoir interaction template: L-10";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-10";
        path = "catalogue/templates/L-10.json";
        revision = "575341d6d6cd56f565bc8557802df9eab62ac99681e4db62178cc47f19d9425c";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-10";
        src = ../../templates;
        installPhase = ''
          cp L-10.json $out
        '';
      };
    };
}
