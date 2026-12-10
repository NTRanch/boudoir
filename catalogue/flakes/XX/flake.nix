{
  description = "Boudoir interaction template: XX";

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
        description = "Boudoir interaction template: XX";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "XX";
        path = "catalogue/templates/XX.json";
        revision = "18109ae860d6c480a17beeef716bf9403fab89ce1ab4bfefed00dce67e7ce3a1";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-XX";
        src = ../../templates;
        installPhase = ''
          cp XX.json $out
        '';
      };
    };
}
