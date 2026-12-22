# Kia Client

A free, simple Minecraft Java Edition launcher for Windows — profiles,
versions, Fabric/Quilt/Forge/NeoForge instances, Modrinth mods and modpacks,
skins, and performance mods, with a clean dark interface.

**Free forever. No pricing, no paywall.**

> Players sign in with their own Microsoft account that owns Minecraft: Java
> Edition. Kia Client is free; Minecraft itself is not. There is no
> offline/cracked account mode in Kia builds.

## Download

Windows builds are produced by GitHub Actions (`.github/workflows/kia-windows.yml`):
push to GitHub, run the **Kia Client Windows build** workflow, and download the
`kia-client-windows-x64` artifact (`kia-client.exe` + `kia.exe` CLI).

The exe is unsigned, so Windows SmartScreen may warn "unknown publisher" —
choose **More info → Run anyway**. This is normal for free launchers without a
code-signing certificate.

## Microsoft sign-in setup (required once, by the maintainer)

Microsoft sign-in needs an Azure application (client) ID approved by Mojang
for the Minecraft services API. Until that approval exists, sign-in fails at
the last step. See `docs/microsoft-auth.md` for the registration steps, then
add the client ID as the `KIA_MSA_CLIENT_ID` GitHub Actions secret (or set the
`ARCTIC_MSA_CLIENT_ID` environment variable when building locally). A public
client ID is not a secret, but it must be Kia's own registration.

## Build from source

```sh
cargo build --release -p arctic-app -p arctic-cli --no-default-features
# target/release/kia-client(.exe) and target/release/kia(.exe)
```

`--no-default-features` keeps offline (username-only) accounts out of the
build; Microsoft accounts only.

## License and credits

Kia Client is a fork of
[Arctic Launcher](https://github.com/brksfrb/arctic-launcher) and is licensed
under **GPL-3.0-or-later** (see `LICENSE`). The full corresponding source is
this repository. Third-party notices are in `THIRD_PARTY_NOTICES`.

Kia Client is not the official Arctic Launcher or Arctic Client and is not
endorsed by Arctic. Arctic names and logos are not used in Kia builds (see
`TRADEMARK.md` for the upstream policy).

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG
OR MICROSOFT.
