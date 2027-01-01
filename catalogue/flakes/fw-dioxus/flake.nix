{
  description = "Dioxus web-app — framework template set (ardor scaffold + wannier cell)";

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
        description = "Dioxus web-app — framework template set (ardor scaffold + wannier cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-dioxus";
        path = "catalogue/templates/fw-dioxus.json";
        revision = "522c38eff8898cbb78163d1ba5b5ec4ede0acf892cba23f15809f0abeb4ef40c";
        source = "Rust framework templates programme, wave W2 Dioxus lane (Owner ruling 2026-12-12 17:49 PT): docs digest from official sources, local-dioxus skill, ardor scaffold build gate, wannier cell registration, boudoir link-record enrolment, theodolite validation";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-dioxus";
        src = ../../templates;
        installPhase = ''
          cp fw-dioxus.json $out
        '';
      };
    };
}
