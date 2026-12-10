{
  description = "Wannier MCP Apps template (rmcp mcp-app-server cell)";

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
        description = "Wannier MCP Apps template (rmcp mcp-app-server cell)";
        family = "cookbook";
        format = "link-record/1";
        license = "Apache-2.0";
        name = "wannier-mcp-apps";
        path = "catalogue/templates/wannier-mcp-apps.json";
        revision = "b118d6934a4ca7fa94b8ca3e830381ad626a491dd4f6c54fa48bd7966a6fb808";
        source = "MCP Apps authoring-assets commission, lane A (Owner ruling 2026-12-09 20:57 PT) — wannier MCP Apps template + boudoir link-record";
        status = "enrolled";
        target = "https://github.com/qompassai/wannier";
      };

      packages.${system}.default = pkgs.stdenvNoCC.mkDerivation {
        name = "boudoir-template-wannier-mcp-apps";
        src = ../../templates;
        installPhase = ''
          cp wannier-mcp-apps.json $out
        '';
      };
    };
}
