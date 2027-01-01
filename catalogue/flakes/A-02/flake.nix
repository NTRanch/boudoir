{
  description = "Boudoir interaction template: A-02";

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
        description = "Boudoir interaction template: A-02";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "A-02";
        path = "catalogue/templates/A-02.json";
        revision = "27691eb28e8a142777fe1d9a5b8af7fafdf7840e8ea9e3b0d1fa7f5fce1714c6";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-A-02";
        src = ../../templates;
        installPhase = ''
          cp A-02.json $out
        '';
      };
    };
}
