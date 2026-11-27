FROM alpine:3.22 AS runtime
ARG TARGETARCH
ARG BINARY_NAME

RUN apk add --no-cache ca-certificates
WORKDIR /app
COPY dist/${TARGETARCH}/${BINARY_NAME} /usr/local/bin/${BINARY_NAME}

CMD ["nike"]
