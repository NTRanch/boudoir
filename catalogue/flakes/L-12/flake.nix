{
  description = "Boudoir interaction template: L-12";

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
        description = "Boudoir interaction template: L-12";
        family = "interaction";
        format = "interaction-entry/1";
        license = "Apache-2.0";
        name = "L-12";
        path = "catalogue/templates/L-12.json";
        revision = "c2d53af89c6f2a7bf5306883bcfe14aecb61fe7036e4fddecc71cf6662f8b93c";
        source = "kama catalogue v1.4";
        status = "enrolled";
        target = "NTRanch/boudoir catalogue (native entry)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-L-12";
        src = ../../templates;
        installPhase = ''
          cp L-12.json $out
        '';
      };
    };
}
