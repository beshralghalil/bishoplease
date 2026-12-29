# syntax=docker/dockerfile:1
# Builds the app for each system. Run it with scripts/build.sh.

# The oldest Debian with WebKitGTK 4.1, because the app needs the glibc it was built with or newer.
FROM rust:1.98.1-slim-bookworm AS base
RUN apt-get update \
  && apt-get install -y --no-install-recommends build-essential ca-certificates cmake curl pkg-config \
  && rm -rf /var/lib/apt/lists/*
COPY --from=node:26-bookworm-slim /usr/local/ /usr/local/
RUN npm install -g pnpm@12.29.0
ENV CI=true
WORKDIR /app

FROM base AS modules
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile

FROM base AS linux-build
RUN apt-get update \
  && apt-get install -y --no-install-recommends file flatpak gstreamer1.0-plugins-base \
    gstreamer1.0-plugins-good librsvg2-dev libwebkit2gtk-4.1-dev patchelf xdg-utils zsync \
  && rm -rf /var/lib/apt/lists/*
# The AppImage tools are AppImages, and containers cannot mount those.
ENV APPIMAGE_EXTRACT_AND_RUN=1
# Where programs such as Gear Lever look for a newer AppImage.
ENV LDAI_UPDATE_INFORMATION="gh-releases-zsync|beshralghalil|bishoplease|latest|bishoplease_*_amd64.AppImage.zsync"
COPY --from=modules /app/node_modules node_modules
COPY . .
RUN --mount=type=cache,id=cargo,target=/usr/local/cargo/registry \
  --mount=type=cache,id=bishoplease-linux,target=target \
  --mount=type=cache,id=tauri,target=/root/.cache/tauri \
  rm -rf target/release/bundle \
  && pnpm tauri build \
  && mkdir /out \
  && cd target/release/bundle \
  && cp appimage/*.AppImage deb/*.deb rpm/*.rpm pacman/PKGBUILD pacman/*.tar.gz /out \
  && cd /out \
  && zsyncmake *.AppImage \
  && readelf -p .upd_info *.AppImage | grep -q gh-releases-zsync \
  && for deb in *.deb; do /app/scripts/flatpak.sh "$deb" "${deb%.deb}.flatpak"; done

# A newer Debian, because the installer needs NSIS 3.09.
FROM rust:1.98.1-slim-trixie AS windows-build
RUN apt-get update \
  && apt-get install -y --no-install-recommends \
    build-essential ca-certificates clang cmake lld llvm nasm nsis pkg-config \
  && rm -rf /var/lib/apt/lists/*
COPY --from=node:26-bookworm-slim /usr/local/ /usr/local/
RUN npm install -g pnpm@12.29.0
ENV CI=true
WORKDIR /app
RUN rustup target add x86_64-pc-windows-msvc && cargo install --locked cargo-xwin@0.25.0
COPY --from=modules /app/node_modules node_modules
COPY . .
# cargo-xwin downloads the Windows SDK from Microsoft into its cache. If that hangs, stop the build
# and start it again: it goes on where it was.
ENV XWIN_ARCH=x86_64
RUN --mount=type=cache,id=cargo,target=/usr/local/cargo/registry \
  --mount=type=cache,id=bishoplease-windows,target=target \
  --mount=type=cache,id=tauri,target=/root/.cache/tauri \
  --mount=type=cache,id=xwin,target=/root/.cache/cargo-xwin \
  rm -rf target/x86_64-pc-windows-msvc/release/bundle \
  && pnpm tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc \
  && mkdir /out \
  && cp target/x86_64-pc-windows-msvc/release/bundle/nsis/*.exe /out

FROM base AS android-build
RUN apt-get update \
  && apt-get install -y --no-install-recommends openjdk-17-jdk-headless unzip \
  && rm -rf /var/lib/apt/lists/*
ENV ANDROID_HOME=/opt/android NDK_HOME=/opt/android/ndk/27.1.12297006
RUN rustup target add aarch64-linux-android \
  && curl -fsSL -o /tmp/tools.zip https://dl.google.com/android/repository/commandlinetools-linux-17093898_latest.zip \
  && echo "004febf4fc1c08a429c3a8bb9811ce5b48c69652  /tmp/tools.zip" | sha1sum -c --quiet \
  && unzip -q /tmp/tools.zip -d /tmp \
  && yes | /tmp/cmdline-tools/bin/sdkmanager --sdk_root=$ANDROID_HOME --licenses > /dev/null \
  && /tmp/cmdline-tools/bin/sdkmanager --sdk_root=$ANDROID_HOME \
    "build-tools;36.0.0" "ndk;27.1.12297006" "platform-tools" "platforms;android-36" "platforms;android-37.0" > /dev/null \
  && rm -rf /tmp/* /root/.android
COPY scripts/android-stockfish.sh scripts/
RUN scripts/android-stockfish.sh
COPY --from=modules /app/node_modules node_modules
COPY . .
# Android only updates an app that has the same key as before. Without yours, a test key is made and
# kept in the cache. The files of your key exist only while this step runs.
RUN --mount=type=cache,id=cargo,target=/usr/local/cargo/registry \
  --mount=type=cache,id=bishoplease-android,target=target \
  --mount=type=cache,id=gradle,target=/root/.gradle \
  --mount=type=cache,id=bishoplease-key,target=/root/.android \
  --mount=type=secret,id=key \
  --mount=type=secret,id=release-key,target=/run/secrets/release.jks \
  --mount=type=secret,id=release-properties,target=/app/src-tauri/gen/android/keystore.properties \
  if [ -f /run/secrets/key ]; then cp /run/secrets/key /root/.android/debug.keystore; fi \
  && pnpm tauri android build --target aarch64 --apk \
  && mkdir /out \
  && cp src-tauri/gen/android/app/build/outputs/apk/universal/release/app-universal-release.apk \
    /out/bishoplease.apk

# Only the finished files, for `--output`.
FROM scratch AS linux
COPY --from=linux-build /out /

FROM scratch AS windows
COPY --from=windows-build /out /

FROM scratch AS android
COPY --from=android-build /out /
