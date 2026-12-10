{
  description = "Boudoir interaction template: XVI";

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
        description = "Boudoir interaction template: XVI";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XVI";
        path = "catalogue/templates/XVI.json";
        revision = "f006a0c1232675fe70d25a017d6b478329b96af19139fb3bee9e05ec26f0cff0";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XVI";
        src = ../../templates;
        installPhase = ''
          cp XVI.json $out
        '';
      };
    };
}
