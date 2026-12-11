{
  description = "Boudoir cookbook template: wannier-mcp-app-repo";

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
        description = "Boudoir cookbook template: wannier-mcp-app-repo";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "wannier-mcp-app-repo";
        path = "catalogue/templates/wannier-mcp-app-repo.json";
        revision = "7f6bb7486ca77ea3ec93420eaa7b6c8e20bfa0938587dc358abc80531a7d5c14";
        source = "estate-authored (Consolidated MCP repo template enrolment, 2026-12-11)";
        status = "enrolled";
        target = "qompassai/wannier catalogue (link-record; cell at cells/rust/templates/rmcp/mcp-app-repo, pinned 84bef41)";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-wannier-mcp-app-repo";
        src = ../../templates;
        installPhase = ''
          cp wannier-mcp-app-repo.json $out
        '';
      };
    };
}
