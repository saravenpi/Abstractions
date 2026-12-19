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
          pathsToLink = [
            "/bin"
            "/etc"
            "/usr"
          ];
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
            nginxConf = pkgs.writeText "nginx.conf" ''
              pid /tmp/nginx.pid;
              error_log /dev/stderr warn;

              events {
                  worker_connections 1024;
              }

              http {
                  include ${pkgs.mailcap}/etc/nginx/mime.types;
                  default_type application/octet-stream;
                  access_log /dev/stdout;

                  client_body_temp_path /var/cache/nginx/client_temp;
                  proxy_temp_path /var/cache/nginx/proxy_temp;
                  fastcgi_temp_path /var/cache/nginx/fastcgi_temp;
                  uwsgi_temp_path /var/cache/nginx/uwsgi_temp;
                  scgi_temp_path /var/cache/nginx/scgi_temp;

                  include /etc/nginx/conf.d/*.conf;
              }
            '';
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
            landingBin = pkgs.writeShellScriptBin "abstractions-landing" ''
              mkdir -p /var/cache/nginx/client_temp /var/cache/nginx/proxy_temp /var/cache/nginx/fastcgi_temp /var/cache/nginx/uwsgi_temp /var/cache/nginx/scgi_temp || true
              exec ${pkgs.nginx}/bin/nginx -p /tmp -c /etc/nginx/nginx.conf -g 'daemon off;' -e /dev/stderr "$@"
            '';
            landing = pkgs.stdenvNoCC.mkDerivation {
              pname = "abstractions-landing";
              inherit version;
              dontUnpack = true;
              installPhase = ''
                mkdir -p "$out/bin" "$out/etc/nginx/conf.d" "$out/usr/share/nginx/html"
                cp "${landingBin}/bin/abstractions-landing" "$out/bin/abstractions-landing"
                cp "${nginxConf}" "$out/etc/nginx/nginx.conf"
                cp "${./site/nginx.conf}" "$out/etc/nginx/conf.d/default.conf"
                cp "${./site/security-headers.conf}" "$out/etc/nginx/security-headers.conf"
                cp -r "${siteRoot}/." "$out/usr/share/nginx/html/"
              '';
              meta.mainProgram = "abstractions-landing";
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
