{
  description = "Fyrox game scene (fw-fyrox)";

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
        description = "Fyrox game scene (fw-fyrox)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-fyrox";
        path = "catalogue/templates/fw-fyrox.json";
        revision = "53075783bcfbaea9992849ccf4c0c1559c91999d5bf30b705d9c9c0be018d6b9";
        source = "Rust framework templates programme, wave W4 Fyrox lane (Owner ruling 2026-12-12 17:49 PT): docs digest from official sources, local-fyrox skill, ardor scaffold build gate, wannier cell registration, boudoir link-record enrolment, theodolite validation";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-fyrox";
        src = ../../templates;
        installPhase = ''
          cp fw-fyrox.json $out
        '';
      };
    };
}
