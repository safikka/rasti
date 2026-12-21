FROM rockylinux:9-minimal

RUN microdnf install -y lksctp-tools ca-certificates tzdata && \
    microdnf clean all

WORKDIR /app

COPY bin/rasti /app/bin/rasti
RUN chmod +x /app/bin/rasti && \
    mkdir -p /app/conf /app/var/log

ENV RUST_LOG=info,rasti=debug

ENTRYPOINT ["/app/bin/rasti"]
CMD ["/app/conf/rasti.toml"]
