FROM alpine:3.24.4

ENV APP_NAME=rblog
ENV APP_ENV=production
ENV SERVER_HOST=0.0.0.0
ENV SERVER_PORT=8080
ENV CACHE_STORE=memory
EXPOSE 8080

RUN addgroup -g 1001 rblog && \
    adduser -D -u 1001 -G rblog rblog

COPY ./rblog /usr/bin/rblog
ADD --chown=rblog:rblog ./data /data

WORKDIR /data

USER rblog

CMD ["/usr/bin/rblog", "serve"]
