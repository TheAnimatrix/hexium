# Hexium

Local voice dictation for Mac, Windows and Linux, built for how India speaks.
Hold a key, talk in Telugu, Hindi, Tamil or English (or all of them at once),
let go, and it pastes.

Hexium is a fork of [Hex](https://github.com/anomalyco/hex). It stays close
to Hex and pulls in its changes every week, adding:

- **Indian languages, mixed with English.** Indic-Transcribe-Flex is built in
  and picked for Telugu, Hindi, Tamil, Kannada, Malayalam, Marathi, Gujarati,
  Punjabi, Urdu and Bangla. It writes each language in its own script and the
  English you mix in as English.
- **No language to pick.** With Indic-Transcribe-Flex on Auto, a small
  language identifier (VoxLingua107, 27 MB) hears which language you are
  speaking each time, in a few tens of milliseconds, so Telugu comes out in
  Telugu, Hindi in Hindi and English in English, mixed or not.
- **Learns from your fixes** (Labs). Correct a word it misheard right after
  dictating, and the spelling goes into Vocabulary, so the next dictation
  writes it that way, with any model, in any language.
- **Quotes what's on screen** (Labs). Say a heading, a label or a short
  message from the window you're in, and it lands in quotes, spelled exactly
  as the window shows it. Both read the open app on your device, on Mac,
  Windows and Linux, and keep nothing.
- **Nothing phones home.** No telemetry and no AI-assistant add-ons. Network
  use is the speech-model download, plus one anonymous look a day at
  Hexium's GitHub releases so the sidebar can offer a new build
  (`HEXIUM_NO_UPDATE_CHECK=1` turns it off).

Everything still runs on your device.

## Download

Grab the latest build from [Releases](https://github.com/TheAnimatrix/hexium/releases):
`hexium-setup-…-windows-x64.exe` for Windows, the `.dmg` for Apple silicon
Macs, or the Linux executable, `.deb` or `.rpm`. Builds are unsigned, so
Windows SmartScreen and macOS Gatekeeper will ask once.

### Arch Linux

On Arch and its relatives (CachyOS, EndeavourOS, Manjaro), add Hexium's
signed pacman repository once, then `pacman -Syu` keeps Hexium updated:

```sh
curl -fsSL https://raw.githubusercontent.com/TheAnimatrix/hexium/dev/hexium/arch/hexium-repo.asc | sudo pacman-key --add -
sudo pacman-key --lsign-key C203C8A7DB3177C796A53501C42E49B986F1342B
printf '\n[hexium]\nServer = https://github.com/TheAnimatrix/hexium/releases/download/arch-x86_64\n' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu hexium-bin
```

On ARM, use `arch-aarch64` instead of `arch-x86_64`. The package installs
`/usr/bin/hex` and replaces `hex-bin`.

**Help wanted: code signing.** Hexium needs a Windows code-signing
certificate (or a sponsor such as SignPath Foundation) and an Apple Developer
ID to ship signed builds. If you can help, please open an issue.

## Contributing

PRs are welcome, and we keep things moving fast: small, focused changes get
merged quickly. Open an issue if you'd rather just describe the problem.

## Credits

- [Hex](https://github.com/anomalyco/hex) by Anomaly Innovations, MIT.
- [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp), MIT.
- Built with Indic-Transcribe-Flex from Bodhan AI / AI4Bharat, under the
  [Indic Open Model License](https://github.com/Bodhan-AI/bodhan-model-info/blob/main/licenses/indic-open-model-license/v1/Indic_Open_Model_License.md).

Hexium's code is MIT licensed. More docs are in [`docs/`](docs/README.md);
how the fork is kept in sync is in [`hexium/`](hexium/README.md).
