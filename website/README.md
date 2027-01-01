# www.whisprtypr.app

The Whisprtypr website. Next.js 16, no other libraries. 51 pages, all static.

```sh
pnpm install
pnpm dev
```

## Put it on Vercel

1. Push this folder to GitHub and import it in Vercel. No settings and no secret keys are needed.
2. Look at the preview address, and try the demo with your own voice.
3. Release the app version that knows Creem licences and the free plan **first**. Older versions can't read a Creem key and stop after the trial.
4. In Creem, open Whisprtypr Pro and Whisprtypr Team, and for each: Delivery, Add, New license key, Limit activations (3 for Pro, 15 for Team). Then turn on "Let apps check keys without an API key".
5. Move the domain. Nothing depends on the old site any more. Its addresses still work here.

## Where things are

| What | Where |
|---|---|
| Plans, prices, Creem products, test scores, home questions | `lib/facts.tsx` |
| Refund days, trial days, offline days, email | `lib/site.ts` (every page and policy reads them) |
| Feature pages | `lib/features.ts` |
| Comparisons | `lib/rivals.ts` (check the prices now and then, and change the date) |
| Race your keyboard | `components/race.tsx` |
| Help, blog and policies | `content/help`, `content/blog`, `content/legal`: one `.md` file is one page |
| Menu and footer | `lib/menu.ts` |
| Free tools (voice typing, audio to text) | `components/writer.tsx`, `components/reader.tsx`, `lib/engine.ts` |
| Languages of the tools | `lib/tongues.ts` |
| Titles and texts in search results | `lib/search.ts` |
| Colours, spacing, type | `app/globals.css` |
| Voice waves turning into text | `components/strands.tsx` |
| Version, download links, What's new | Nothing to do: they follow the newest GitHub release |

**New blog post:** copy a file in `content/blog`, change the lines at the top and the text. The file name is the address.

## Search engines

Do these once, on the day the site goes live:

1. In Vercel, Domains: `www.whisprtypr.app` is the site, and `whisprtypr.app` redirects to it (308). The address in `lib/site.ts` must be the one that does not redirect.
2. [Google Search Console](https://search.google.com/search-console): add the domain property `whisprtypr.app`, which covers both addresses. If you choose the HTML tag, put its code in Vercel as `GOOGLE_SITE_VERIFICATION` and deploy again.
3. There, open Sitemaps and send `https://www.whisprtypr.app/sitemap.xml`. The old site's robots.txt pointed to a sitemap on whisprtypr.com, which isn't ours, so Google may never have had the right one.
4. Under URL inspection, ask for indexing of `/`, `/voice-typing-online`, `/audio-to-text`, `/typing-vs-speaking` and `/voice-typing-for-windows`.
5. [Bing Webmaster Tools](https://www.bing.com/webmasters): import from Search Console. Or use the code as `BING_SITE_VERIFICATION`.
6. `npm run indexnow` tells Bing and others about every page. Google does not take part in it.

After every change: `npm run build`, then `npm run seo`. It finds titles that are too long, two pages with the same text, dead links, and pages missing from the sitemap.

**A new page** needs a line in `lib/search.ts`. That also puts it in the sitemap. Then run `scripts/share-images.py` for its share picture (the top of that file says how).

**When you rewrite a page,** put the date in `CHANGED` in `lib/pages.ts`.

**Once a month** open Search Console, Performance. Pages with many impressions and few clicks need a better title. Searches you didn't expect are ideas for the next page.

Don't add star ratings to the structured data until there are real reviews on the page. Google punishes made-up ones.

## Paying

Buttons open `creem.io/payment/<product>`. Creem shows the licence key after the payment and sends it by email.

## The real-voice demo

The visitor picks a language, allows the microphone, and the browser downloads a speech model for it (about 35 MB, kept for next time). All recognition runs in their browser. No audio is uploaded. The models come from GitHub, with Hugging Face as a spare: the addresses are in `lib/engine.ts`. If the site gets a lot of visitors, host the model files yourself and set `NEXT_PUBLIC_MODEL_HOST`.

The speech engine is open source under Apache-2.0. Keep `public/engine/LICENSE` and the note at the top of `worker.js`: the licence asks for them.

**No model names on the site.** Pages say "the free speech model" or "the one marked Free". The changelog leaves out release-note lines that name one.

 The Geist font is under the SIL Open Font License (`app/fonts/`).
