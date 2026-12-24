FROM alpine:3.24@sha256:f59abe656b692d901e184be3445e084786602108599d2a51d229c0f5a48c71bf AS runtime
ARG GIT_SHA=unknown
LABEL org.opencontainers.image.revision=$GIT_SHA
RUN apk add --no-cache nginx nginx-mod-http-brotli \
    && rm -rf /etc/nginx/http.d /etc/nginx/nginx.conf /var/lib/nginx/html \
    && mkdir -p /etc/nginx/conf.d /var/www/acme /usr/share/nginx/edge-pages
COPY nginx.conf /etc/nginx/nginx.conf
COPY conf.d/ /etc/nginx/conf.d/
COPY not-found.html unavailable.html /usr/share/nginx/edge-pages/
EXPOSE 8080 8443
USER 100:101
HEALTHCHECK --interval=15s --timeout=3s --start-period=5s --retries=3 \
    CMD ["wget", "-qO-", "http://127.0.0.1:8080/healthz"]
CMD ["nginx", "-e", "/dev/stderr", "-g", "daemon off;"]
