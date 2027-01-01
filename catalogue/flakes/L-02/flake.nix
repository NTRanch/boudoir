{
  description = "Boudoir interaction template: L-02";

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
        description = "Boudoir interaction template: L-02";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-02";
        path = "catalogue/templates/L-02.json";
        revision = "a3ee3ca55f609904d8ff907148b63a28ce25d6ad0e8fa2b13755e98e6c153d1c";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-02";
        src = ../../templates;
        installPhase = ''
          cp L-02.json $out
        '';
      };
    };
}
