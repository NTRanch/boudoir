{
  description = "Boudoir interaction template: L-08";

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
        description = "Boudoir interaction template: L-08";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-08";
        path = "catalogue/templates/L-08.json";
        revision = "65fef560f726f83e9ea8abde01501480924ce1faa767b4c2eb91331b61ed563f";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-08";
        src = ../../templates;
        installPhase = ''
          cp L-08.json $out
        '';
      };
    };
}
