{
  description = "Boudoir interaction template: A-04";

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
        description = "Boudoir interaction template: A-04";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "A-04";
        path = "catalogue/templates/A-04.json";
        revision = "576d7d8055d12a9b15dd2494df4a6b07947b0969130d11e6c946cbc59f6620ce";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-A-04";
        src = ../../templates;
        installPhase = ''
          cp A-04.json $out
        '';
      };
    };
}
