# The Whisprtypr website

The code of [www.whisprtypr.app](https://www.whisprtypr.app): a [Next.js](https://nextjs.org) site without other libraries.

## Run it

```sh
cd website
pnpm install
pnpm dev
```

Open http://localhost:3000. Everything works without settings. `.env.example` lists the optional ones.

## Where things are

| What | Where |
|---|---|
| Help, blog and policies | `content/help`, `content/blog`, `content/legal`. One `.md` file is one page |
| Feature pages | `lib/features.ts` |
| Plans and the questions on the home page | `lib/facts.tsx` |
| Comparisons with other apps | `lib/rivals.ts` |
| Page titles and descriptions | `lib/search.ts` |
| Menu and footer | `lib/menu.ts` |
| Free tools in the browser | `components/writer.tsx`, `components/reader.tsx`, `lib/engine.ts` |
| Colours, spacing, type | `app/globals.css` |

## Help us with it

The help pages are the easiest place to start: if a step is wrong or hard to follow, change the file in `content/help` and open a pull request.

- Write short, plain sentences, and say what to press.
- Speech models are not named on the site. Pages say "the free speech model" instead.
- A claim about another app needs a link to where it says so, and the date you looked.
- A new page needs a line in `lib/search.ts`.

Before you open a pull request:

```sh
pnpm build
pnpm seo
```

`pnpm seo` finds dead links, titles that are too long, and pages with the same text.

The general rules are in [CONTRIBUTING.md](../CONTRIBUTING.md).

## Your voice in the browser

The voice demo and the free tools recognise speech inside the visitor's browser. It downloads a speech model once, and no sound is uploaded.

## Licences

The site is under the [AGPL-3.0](../LICENSE), like the app. The speech engine in `public/engine` is under Apache 2.0 and the Geist font in `app/fonts` under the SIL Open Font License; both keep their licence files. The name and the logo stand for this project, so please give your own version another name.
