FROM ubuntu:24.04

ARG DEBIAN_FRONTEND=noninteractive
ARG USERNAME=stencila
ARG USER_UID=1000
ARG USER_GID=${USER_UID}

ENV DEBIAN_FRONTEND=${DEBIAN_FRONTEND}

# Metadata labels
LABEL org.opencontainers.image.title="Stencila Workspace" \
      org.opencontainers.image.description="Stencila's CI workspace" \
      org.opencontainers.image.vendor="Stencila" \
      org.opencontainers.image.url="https://github.com/stencila/stencila/tree/main/workspace#readme" \
      org.opencontainers.image.source="https://github.com/stencila/stencila/tree/main/workspace"

# Install core packages for workspace tooling
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
        git \
        sudo \
        gnupg \
        dirmngr \
        unzip && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /home

# Configure the stencila user
RUN set -eux; \
    if getent group "${USER_GID}" >/dev/null; then \
        existing_group="$(getent group "${USER_GID}" | cut -d: -f1)"; \
        if [ "${existing_group}" != "${USERNAME}" ]; then \
            groupmod -n "${USERNAME}" "${existing_group}"; \
        fi; \
    else \
        groupadd --gid "${USER_GID}" "${USERNAME}"; \
    fi; \
    if getent passwd "${USER_UID}" >/dev/null; then \
        existing_user="$(getent passwd "${USER_UID}" | cut -d: -f1)"; \
        if [ "${existing_user}" != "${USERNAME}" ]; then \
            usermod -l "${USERNAME}" "${existing_user}"; \
        fi; \
        usermod -g "${USER_GID}" "${USERNAME}"; \
        usermod -d "/home/${USERNAME}" -m "${USERNAME}"; \
        usermod -s /bin/bash "${USERNAME}"; \
    elif id -u "${USERNAME}" >/dev/null 2>&1; then \
        usermod -u "${USER_UID}" "${USERNAME}"; \
        usermod -g "${USER_GID}" "${USERNAME}"; \
        usermod -d "/home/${USERNAME}" -m "${USERNAME}"; \
        usermod -s /bin/bash "${USERNAME}"; \
    else \
        useradd --uid "${USER_UID}" --gid "${USER_GID}" -m -s /bin/bash "${USERNAME}"; \
    fi; \
    echo "${USERNAME} ALL=(root) NOPASSWD:ALL" > /etc/sudoers.d/${USERNAME}; \
    chmod 0440 /etc/sudoers.d/${USERNAME} && \
    chmod g+rw /home && \
    mkdir -p /home/workspace && \
    chown -R ${USERNAME}:${USERNAME} /home/workspace && \
    chown -R ${USERNAME}:${USERNAME} "/home/${USERNAME}"

ENV LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    HOME=/home/workspace \
    FORCE_COLOR=1

WORKDIR /home/workspace

# Use bash for subsequent RUN commands
SHELL ["/bin/bash", "-c"]

# Import GPG keys and add package repositories for GitHub CLI and CRAN
RUN curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg | dd of=/usr/share/keyrings/githubcli-archive-keyring.gpg && \
    chmod go+r /usr/share/keyrings/githubcli-archive-keyring.gpg && \
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/usr/share/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" \
    | tee /etc/apt/sources.list.d/github-cli.list && \
    export GNUPGHOME="$(mktemp -d)" && \
    chmod 700 "${GNUPGHOME}" && \
    gpg --batch --homedir "${GNUPGHOME}" --no-default-keyring --keyring /usr/share/keyrings/cran-archive-keyring.gpg --keyserver keyserver.ubuntu.com --recv-keys 51716619E084DAB9 && \
    rm -rf "${GNUPGHOME}" && \
    echo "deb [signed-by=/usr/share/keyrings/cran-archive-keyring.gpg] https://cloud.r-project.org/bin/linux/ubuntu noble-cran40/" \
    | tee /etc/apt/sources.list.d/cran.list

# Update & install packages, then prepare R library directory for non-root user
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        build-essential \
        gh \
        pandoc \
        r-base \
        # Chromium dependencies (needed for headless Chrome)
        libasound2t64 \
        libatk-bridge2.0-0 \
        libatk1.0-0 \
        libcups2 \
        libdrm2 \
        libgbm1 \
        libgtk-3-0 \
        libnspr4 \
        libnss3 \
        libxcomposite1 \
        libxdamage1 \
        libxfixes3 \
        libxkbcommon0 \
        libxrandr2 && \
    apt-get clean && \
    rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/* && \
    mkdir -p /usr/local/lib/R/site-library && \
    chmod -R 0777 /usr/local/lib/R/site-library

# Install Chromium for Testing (proper binary, not Snap wrapper)
# This provides a real Chromium binary that works in containers
RUN CHROME_VERSION=$(curl -s https://googlechromelabs.github.io/chrome-for-testing/LATEST_RELEASE_STABLE) && \
    curl -fsSL "https://storage.googleapis.com/chrome-for-testing-public/${CHROME_VERSION}/linux64/chrome-linux64.zip" -o /tmp/chrome.zip && \
    unzip -q /tmp/chrome.zip -d /opt && \
    ln -s /opt/chrome-linux64/chrome /usr/local/bin/chromium && \
    ln -s /opt/chrome-linux64/chrome /usr/local/bin/chromium-browser && \
    rm /tmp/chrome.zip

# Switch to non-root user for remaining installations
# This improves security and ensures user-level tools are installed in the correct location
# All subsequent RUN commands execute as ${USERNAME} (stencila)
USER ${USERNAME}

# Install mise (tool version manager) and uv (Python package manager)
RUN curl -LsSf https://mise.run | sh && \
    curl -LsSf https://astral.sh/uv/install.sh | sh

# Update PATH for above installs
ENV PATH="/home/workspace/.local/bin:${PATH}"

# Install Python and tools using uv
# This places ruff and pyright in /home/workspace/.local/bin which is on $PATH
RUN uv python install && \
    uv tool install ruff && \
    uv tool install pyright[nodejs] && \
    rm -rf /tmp/* ~/.cache/*

# Install R package management tools
RUN Rscript -e "install.packages(c('pak', 'renv'))"
ENV RENV_CONFIG_PAK_ENABLED=TRUE

# Install the standalone Stencila CLI
ARG STENCILA_VERSION=latest
RUN set -o pipefail; \
    curl -fsSL https://stencila.io/install.sh | bash -s -- "${STENCILA_VERSION}" /home/workspace/.local/bin && \
    stencila --version

# Copy over dependency specification files first to maximize cache reuse
# Only copy files needed for package installation - changes to other files (like *.sh scripts)
# won't invalidate this layer and trigger expensive package reinstallation
RUN mkdir -p /home/workspace/stencila/defaults
COPY --chown=${USERNAME}:${USERNAME} defaults/pyproject.toml defaults/DESCRIPTION /home/workspace/stencila/defaults/

# Install default packages for Python and R so that they are cached in the image
# Use increased HTTP timeout (300s) to handle slow connections during Docker builds
# Set INSTALL_PACKAGES=false for faster testing builds (e.g. `make build-fast`)
ARG INSTALL_PACKAGES=true
RUN if [ "$INSTALL_PACKAGES" = "true" ]; then \
        cd /home/workspace/stencila/defaults && \
        UV_HTTP_TIMEOUT=300 uv sync && \
        Rscript -e "renv::install()"; \
    else \
        echo "Skipping Python/R package installation (INSTALL_PACKAGES=$INSTALL_PACKAGES)"; \
    fi

# Copy remaining workspace default files (e.g. scripts) after package installation
# This prevents changes to these files from invalidating the package installation layer
COPY --chown=${USERNAME}:${USERNAME} defaults/*.sh /home/workspace/stencila/defaults/

# Copy entrypoint script last
# This is the most frequently modified file during development, so keeping it last
# ensures changes don't invalidate any cached layers above
COPY entrypoint.sh .

ENTRYPOINT ["/bin/bash", "entrypoint.sh"]
