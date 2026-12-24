FROM node:24-alpine AS build
WORKDIR /app
COPY index.html motor.js nativos.js busca.js fontes.js indice.js ./
COPY ia/modelos.js ./ia/
COPY documentos ./documentos/
COPY scripts/site.cjs ./scripts/
RUN node scripts/site.cjs
FROM nginxinc/nginx-unprivileged:alpine
COPY --from=build /app/site/ /usr/share/nginx/html/
EXPOSE 8080
