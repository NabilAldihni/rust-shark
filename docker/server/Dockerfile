FROM alpine:latest

RUN apk add --no-cache nginx openssl

RUN mkdir -p /run/nginx

COPY nginx.conf /etc/nginx/nginx.conf

RUN mkdir -p /etc/nginx/ssl

RUN openssl req -x509 -nodes -days 365 \
    -newkey rsa:2048 \
    -keyout /etc/nginx/ssl/server.key \
    -out /etc/nginx/ssl/server.crt \
    -subj "/CN=server"

EXPOSE 80 443

CMD ["nginx", "-g", "daemon off;"]