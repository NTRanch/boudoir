{
  description = "Yew web-app — framework template set (ardor scaffold + wannier cell)";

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
        description = "Yew web-app — framework template set (ardor scaffold + wannier cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-yew";
        path = "catalogue/templates/fw-yew.json";
        revision = "fb5368e117a46cfcbc956177b845dc6ce014ff3c795e4ed81d86837c98fa9a4e";
        source = "Rust framework templates programme, wave W2 Yew lane (Owner ruling 2026-12-12 17:49 PT): docs digest from official sources, local-yew skill, ardor scaffold build gate, wannier cell registration, boudoir link-record enrolment, theodolite validation";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-yew";
        src = ../../templates;
        installPhase = ''
          cp fw-yew.json $out
        '';
      };
    };
}
