# Contributing to Whisprtypr

Thank you for helping. Code is one way; a clear bug report, a better sentence in the help pages, or trying the app in your language helps as much.

- **Found a bug?** Open a [bug report](https://github.com/The-WhisprTypr/whisprtypr/issues/new?template=bug_report.yml).
- **Have a question or an idea?** Start a [discussion](https://github.com/The-WhisprTypr/whisprtypr/discussions).
- **Want to write code?** Look for [good first issues](https://github.com/The-WhisprTypr/whisprtypr/labels/good%20first%20issue). For anything larger than a day of work, ask in an issue first, so that nobody builds something we cannot take.

## Run the app

You need [Node.js LTS](https://nodejs.org), [pnpm 9](https://pnpm.io/installation), [Rust](https://rustup.rs) 1.90 or newer, CMake, and libclang. About 15 GB of free disk space. The first build can take half an hour, later ones about a minute.

**Ubuntu or Debian**

```sh
sudo apt install build-essential clang cmake pkg-config libclang-dev libssl-dev libasound2-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev libxdo-dev
```

**macOS**

```sh
xcode-select --install
brew install cmake
export LIBCLANG_PATH="$(dirname "$(dirname "$(xcrun -f clang)")")/lib"
eval "$(scripts/setup-macos.sh)"   # gets ONNX Runtime; run it in every new terminal
```

**Windows**

Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with "Desktop development with C++", [CMake](https://cmake.org/download/) and [LLVM](https://github.com/llvm/llvm-project/releases). If libclang is not found, set `LIBCLANG_PATH` to `C:\Program Files\LLVM\bin`. If the computer runs out of memory, add `-j 1` to cargo commands.

**Then, on every system**

```sh
pnpm install
pnpm tauri:dev
```

Changes in `src/` show up at once. Changes in `src-tauri/` build and start the app again.

### Good to know while you work on it

- **Pro features:** a new installation has all of them for 7 days. After that, start a development build with `WHISPRTYPR_PLAN=pro pnpm tauri:dev`, or `free` to see the free plan. Released builds ignore it.
- **Nothing is reported:** your own builds send no error reports, and usage numbers stay on your computer.
- **Your data:** development and installed versions share the same settings and history. Set `XDG_DATA_HOME` to another folder on Linux to keep them apart.

## Where things are

| Folder | What is in it |
|---|---|
| `src/components` | The screens. `page.tsx` has the building blocks that every page uses |
| `src/lib`, `src/store`, `src/hooks` | Calls to the backend, the state, the shortcuts |
| `src-tauri/src/commands` | Everything the screens can ask for. New ones are also listed in `lib.rs` |
| `src-tauri/src/transcription` | The speech models: list and downloads (`models.rs`), and one file for each kind |
| `src-tauri/src/live` | Typing while somebody is still speaking |
| `src-tauri/src/meeting` | Listening to a call, cutting it into phrases, the minutes |
| `src-tauri/src/translation` | Translation on the computer |
| `src-tauri/src/post_process`, `ai_formatting` | Fillers, punctuation, commands, code, AI clean-up |
| `src-tauri/src/text_inject` | Typing into other applications, different on each system |
| `src-tauri/src/database` | Settings and history (SQLite) |
| `src-tauri/tests` | Tests from the outside. Small tests are next to the code |
| `src-tauri/vendor` | Libraries we had to change, see the [README](src-tauri/vendor/README.md) there |
| `website` | [whisprtypr.app](https://www.whisprtypr.app), a separate Next.js project with its own README |

**To add a speech model:** its files and checksums go into `transcription/models.rs`, its entry into `database/schema.rs` and `src/types/index.ts`, and its languages into `utils/mod.rs`. If it is a new kind, copy the shape of `transcription/cohere_nano.rs`. We need a licence that allows paid apps, and a test with real speech.

**To improve the words of a language:** fillers and spoken punctuation are in `src-tauri/src/post_process`. They are good places to start, and we cannot check every language ourselves.

## Before you open a pull request

```sh
pnpm run typecheck
cd src-tauri && cargo test
```

GitHub runs the same on Windows and Linux and builds the app on all three systems.

- One pull request does one thing.
- New behaviour comes with a test. Tests use no internet and no real accounts.
- Say what you tried by hand, and on which system. Typing into other apps, microphones and shortcuts behave differently on each.
- If people will notice the change, add a line to `CHANGELOG.md` and update the help page in `website/content/help`.
- Texts in the app are short and plain, and say what happens.
- Used an AI assistant? Fine. Read and test what it wrote, because you answer for it.
- No licence keys, passwords, models or recordings of other people.

Somebody usually answers within a few days. If nobody does within a week, write a comment.

## Licence

Whisprtypr is licensed under the [AGPL-3.0](LICENSE), and so is everything you contribute. You keep the copyright of your work. The project sells ready-made builds with a Pro licence; that money pays for the work, and the code of every Pro feature is in this repository.

Everybody here follows the [code of conduct](CODE_OF_CONDUCT.md).
