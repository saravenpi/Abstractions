{
  description = "Abstractions, a pixelated low-poly island exploration game";

  inputs.studio.url = "git+https://forge.facile.studio/FacileStudio/studio.nix?ref=refs/tags/v0.9.0";

  outputs =
    { studio, ... }:
    let
      inherit (studio.lib) lib forAll;
      version = (fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
      project = studio.lib.mkProject {
        name = "abstractions";
        root = ./.;
        imageApps = [ "landing" ];
        imageConfig.landing = {
          name = "abstractions-landing";
          tag = version;
          port = 80;
        };
        filetConfig = {
          ignore = [
            ".git"
            "node_modules"
            "vendor"
            "dist"
            "build"
            "target"
            "testdata"
            ".venv"
            "__pycache__"
            "data"
            "examples"
            ".direnv"
            "result"
            "result-*"
          ];
          extensions = [
            ".rs"
            ".sh"
          ];
          limits = {
            fileLines = 250;
            funcsPerFile = 8;
            lineLength = 120;
            params = 5;
            nesting = 4;
            complexity = 10;
          };
          style = {
            banInlineComments = true;
            banTODO = true;
            banTrailingSpace = true;
          };
          disabled = [ ];
        };
        packages =
          pkgs:
          let
            siteRoot = lib.cleanSourceWith {
              src = ./site;
              filter =
                path: _type:
                !(builtins.elem (baseNameOf path) [
                  "Dockerfile"
                  "nginx.conf"
                  "security-headers.conf"
                  "SHOTS.md"
                  "shots.sh"
                  "tools"
                ]);
            };
            caddyfile = pkgs.writeText "abstractions-landing-Caddyfile" ''
              {
                admin off
              }

              :80 {
                root * ${siteRoot}
                encode zstd gzip
                header {
                  X-Frame-Options "DENY"
                  X-Content-Type-Options "nosniff"
                  Referrer-Policy "strict-origin-when-cross-origin"
                }
                file_server
              }
            '';
            landing = pkgs.writeShellApplication {
              name = "abstractions-landing";
              runtimeInputs = [ pkgs.caddy ];
              text = ''
                export XDG_DATA_HOME=/tmp/caddy-data
                export XDG_CONFIG_HOME=/tmp/caddy-config
                exec caddy run --adapter caddyfile --config ${caddyfile}
              '';
            };
          in
          {
            inherit landing;
          };
      };
    in
    project
    // {
      devShells = forAll (
        pkgs:
        let
          base = project.devShells.${pkgs.stdenv.hostPlatform.system}.default;
        in
        {
          default = base.overrideAttrs (old: {
            nativeBuildInputs =
              (old.nativeBuildInputs or [ ])
              ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux (
                with pkgs;
                [
                  pkg-config
                  alsa-lib
                  udev
                  wayland
                  libxkbcommon
                ]
              );
          });
        }
      );
    };
}
