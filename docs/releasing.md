# Releasing

1. Push commits to `main`. Their messages decide the version:

   | Message | Next version |
   |---|---|
   | `fix: …` | 0.1.0 → 0.1.1 |
   | `feat: …` | 0.1.0 → 0.2.0 |
   | `feat!: …` (old data or settings stop working) | 0.1.0 → 0.2.0, from 1.0 on 1.0.0 → 2.0.0 |
   | `docs: …`, `ci: …`, `refactor: …`, `test: …`, `chore: …` | No release |

2. GitHub keeps a pull request open with the next version and the changelog. Merge it when you want to release.
3. The packages for Linux, Windows and Android are built and added to a draft. When all of them are there, the release is published.

If a build fails, run the failed jobs again. The draft stays hidden until then.

To choose a version yourself, such as 1.0.0, add the line `Release-As: 1.0.0` at the end of a commit message.

To try the builds without a release, run the workflow "Release" by hand. The packages are attached to the run.

## Check a download

```sh
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo beshralghalil/bishoplease
```

## Set up once

**Pull requests.** In Settings → Actions → General, turn on "Allow GitHub Actions to create and approve pull requests".

**Environment.** In Settings → Environments, make one called `release` and allow only the branch `main`. The Android key goes there.

**Android key.** Every version must have the same key, or phones refuse the update. Make it once and keep a copy somewhere safe:

```sh
openssl req -x509 -newkey rsa:4096 -sha256 -days 10000 -subj "/CN=Bishop, Please" -keyout key.pem -out cert.pem
openssl pkcs12 -export -name bishoplease -inkey key.pem -in cert.pem -out bishoplease.p12
base64 -w0 bishoplease.p12 | gh secret set ANDROID_KEY --env release
gh secret set ANDROID_KEY_PASSWORD --env release
rm key.pem cert.pem
```

The last secret is the password you gave `bishoplease.p12`.
