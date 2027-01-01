{
  description = "MCP Salvo Server — fleet-shape template, Salvo-hosted HTTP face (wannier cell)";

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
        description = "MCP Salvo Server — fleet-shape template, Salvo-hosted HTTP face (wannier cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "wannier-mcp-salvo-server";
        path = "catalogue/templates/wannier-mcp-salvo-server.json";
        revision = "b20b2e3e2b448aca3e561bc0f71df24537939a377ad9ff46b0a0a13f0dffb909";
        source = "Salvo template enrolment (Owner ruling 2026-12-12 08:28 PT) — wannier catalogue registration 75ffda2, boudoir link-record enrolment, gunsmith + bespoke validation";
        status = "enrolled";
        target = "https://github.com/qompassai/wannier";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-wannier-mcp-salvo-server";
        src = ../../templates;
        installPhase = ''
          cp wannier-mcp-salvo-server.json $out
        '';
      };
    };
}
