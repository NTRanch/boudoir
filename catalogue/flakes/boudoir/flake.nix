{
  description = "Boudoir";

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
        description = "Boudoir";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "boudoir";
        path = "catalogue/templates/boudoir.json";
        revision = "a1ecb6a60bee4442649183323bec0c4428dee7de78cc8adbedd8c37592919f01";
        source = "boudoir pipeline validation programme, TEMPLATE lane (Owner commission 2026-12-07)";
        status = "enrolled";
        target = "https://github.com/NTRanch/boudoir";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-boudoir";
        src = ../../templates;
        installPhase = ''
          cp boudoir.json $out
        '';
      };
    };
}
