# Tiger Style Nginx — Reference Module and Repository Layout

Detail for `TIGER_STYLE_NGINX.md` §§34–35. Open when starting a config from the reference, copying its bounds/header/keepalive shape, or laying out a configuration repository. Section numbers match the main guide.

---

## 34. Reference Module

The reference is one complete main configuration: a static site and
one proxied API, with the bounds, zones, upstream, and failure
behaviour this guide prescribes. It obeys every rule: times and sizes
carry units (§9), the header set is complete in the only context that
defines it (§32), the default server refuses unknown names (§7, §18),
the proxied location assembles the full keepalive trio (§16), and the
health endpoint is exact-matched and silent in the logs (§31, §16).

Contract summary: bodies at most **1 MiB**, API rate **10 r/s** with a
burst of 20, proxy waits **2 s** to connect and **10 s** to answer,
at most **2 workers × 512 connections** (§21's arithmetic is the
comment at the events block).

Validate by extracting the block to a scratch prefix (§27):
`nginx -t -p <scratch> -c nginx.conf` must exit 0, then run the
§28 probes against that instance.

```nginx
# Edge node for example.qompass.ai: a static site plus one API
# upstream. Contract (guide section 1): only the locations below are
# public; bodies are at most 1 MiB; the API is rate-limited per
# client address; an unmatched Host is refused silently.
# Prefix assumption: paths are relative to the deployment prefix.

error_log logs/error.log warn;
pid logs/nginx.pid;
worker_processes 2;
# Headroom for worker_connections x 2 (client + upstream, section 21).
worker_rlimit_nofile 2048;

events {
    worker_connections 512;
}

http {
    log_format main '$remote_addr "$request_method $uri" $status '
                    '$body_bytes_sent rt=$request_time '
                    'urt=$upstream_response_time reqid=$request_id';
    access_log logs/access.log main;

    client_max_body_size 1m;
    client_body_timeout 10s;
    client_header_timeout 10s;
    keepalive_timeout 15s;
    send_timeout 10s;
    server_tokens off;

    sendfile on;
    tcp_nopush on;

    # Temp paths live under this deployment's prefix (section 19),
    # never at the build's compiled-in defaults: a scratch instance
    # and the packaged instance must not share spill space.
    client_body_temp_path client_body_temp;
    proxy_temp_path proxy_temp;
    fastcgi_temp_path fastcgi_temp;
    uwsgi_temp_path uwsgi_temp;
    scgi_temp_path scgi_temp;

    # The served set is small and deliberate; the deployment that
    # needs the full table includes mime.types instead of this block.
    types {
        text/html html;
        text/css css;
        application/javascript js;
        image/svg+xml svg;
        image/png png;
        font/woff2 woff2;
    }
    default_type application/octet-stream;

    limit_req_zone $binary_remote_addr zone=api_rate:10m rate=10r/s;

    upstream api_backend {
        least_conn;
        server 127.0.0.1:9001 max_fails=3 fail_timeout=10s;
        server 127.0.0.1:9002 max_fails=3 fail_timeout=10s;
        keepalive 32;
    }

    # Unknown names meet a closed door, never an application.
    server {
        listen 127.0.0.1:8080 default_server;
        server_name _;
        return 444;
    }

    server {
        listen 127.0.0.1:8080;
        server_name example.qompass.ai;

        root html;
        index index.html;

        # Complete header set for this server (section 32): no child
        # context defines add_header, so these inherit everywhere.
        add_header X-Content-Type-Options "nosniff" always;
        add_header X-Frame-Options "DENY" always;
        add_header Referrer-Policy "no-referrer" always;

        location = /healthz {
            access_log off;
            default_type text/plain;
            return 200 "ok";
        }

        location /api/ {
            limit_req zone=api_rate burst=20 nodelay;
            proxy_pass http://api_backend;
            proxy_http_version 1.1;
            proxy_set_header Connection "";
            proxy_set_header Host $host;
            proxy_set_header X-Request-Id $request_id;
            proxy_set_header X-Real-IP $remote_addr;
            proxy_connect_timeout 2s;
            proxy_read_timeout 10s;
            proxy_send_timeout 10s;
        }

        location ~ /\. {
            deny all;
        }

        location / {
            try_files $uri $uri/ =404;
        }
    }
}
```

This is a deliberately small reference for contracts and bounds, not
a claim to exercise TLS termination or caching; §33 states the TLS
floor a public listener adds, and its file set is validated the same
way with the certificate files present.

---

## 35. Suggested Repository Layout

A minimal configuration repository keeps the main config, its role
files, and its test fixtures together, and the deployment wrapper
beside them:

```text
nginx/
  nginx.conf            # main + events + http policy; includes servers/
  servers/
    edge.conf           # context: http — the reference module's role files
  test/
    run_probes.sh       # the section 28 probes against a scratch prefix
    html/               # fixture tree the scratch instance serves
  deploy.sh             # nginx -t, then reload; never restart-first (section 20)
```

Secrets (keys) never live in the repository (§19); paths in the
config point at the deployment's secret store locations.
