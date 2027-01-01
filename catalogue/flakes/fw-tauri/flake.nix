{
  description = "Tauri desktop-app — framework template set (ardor scaffold + wannier cell)";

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
        description = "Tauri desktop-app — framework template set (ardor scaffold + wannier cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-tauri";
        path = "catalogue/templates/fw-tauri.json";
        revision = "762a6607a9540bd05723507493201858fac4c88075515e2785a9bd7e21abf8c3";
        source = "Rust framework templates programme, wave W3 Tauri lane (Owner ruling 2026-12-12 17:49 PT): docs digest from official sources, local-tauri skill, ardor scaffold build gate, wannier cell registration, boudoir link-record enrolment, theodolite validation";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-tauri";
        src = ../../templates;
        installPhase = ''
          cp fw-tauri.json $out
        '';
      };
    };
}
