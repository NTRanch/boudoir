{
  description = "Leptos web-app — framework template set (ardor scaffold + wannier cell)";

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
        description = "Leptos web-app — framework template set (ardor scaffold + wannier cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "fw-leptos";
        path = "catalogue/templates/fw-leptos.json";
        revision = "cb0a1307579768e9b23e2da2ff4ff9faa4fada3cadcfb0dcf29c6321de89f6da";
        source = "Rust framework templates programme, wave W2 Leptos lane (Owner ruling 2026-12-12 17:49 PT): docs digest from official sources, local-leptos skill extension, ardor scaffold build gate, wannier cell registration, boudoir link-record enrolment, theodolite validation";
        status = "enrolled";
        target = "https://github.com/NTRanch/ardor";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-fw-leptos";
        src = ../../templates;
        installPhase = ''
          cp fw-leptos.json $out
        '';
      };
    };
}
