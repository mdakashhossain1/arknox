FROM google/cloud-sdk:slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl gnupg \
    && install -d /usr/share/keyrings \
    && curl --fail --silent --show-error https://www.postgresql.org/media/keys/ACCC4CF8.asc | gpg --dearmor -o /usr/share/keyrings/pgdg.gpg \
    && . /etc/os-release \
    && echo "deb [signed-by=/usr/share/keyrings/pgdg.gpg] https://apt.postgresql.org/pub/repos/apt ${VERSION_CODENAME}-pgdg main" > /etc/apt/sources.list.d/pgdg.list \
    && apt-get update \
    && apt-get install -y --no-install-recommends postgresql-client-17 \
    && rm -rf /var/lib/apt/lists/*
COPY scripts/db/dump-to-gcs.sh /usr/local/bin/dump-to-gcs.sh
RUN sed -i "s/\r$//" /usr/local/bin/dump-to-gcs.sh && chmod +x /usr/local/bin/dump-to-gcs.sh
ENTRYPOINT ["/usr/local/bin/dump-to-gcs.sh"]
CMD ["arknox-db-backups"]
