import { features } from "./features";
import { rivals } from "./rivals";
import { EMAIL, GITHUB } from "./site";

export type Item = { name: string; href: string; about?: string; lang?: string };
export type Group = { name: string; items: Item[]; all?: Item };

export const menu: (Item | Group)[] = [
  { name: "Features", items: features.map((f) => ({ name: f.menu, href: `/features/${f.slug}`, about: f.short })), all: { name: "All features", href: "/features", about: "Everything the app does, on one page" } },
  {
    name: "Free tools",
    items: [
      { name: "Voice typing online", href: "/voice-typing-online", about: "Speak in the browser, copy the text" },
      { name: "Audio to text", href: "/audio-to-text", about: "Voice notes, MP3 and video" },
      { name: "Race your keyboard", href: "/typing-vs-speaking", about: "How much faster is your voice?" },
    ],
    all: { name: "Get the app", href: "/download", about: "Type by voice in every program" },
  },
  { name: "Pricing", href: "/pricing" },
  {
    name: "Resources",
    items: [
      { name: "Help", href: "/help", about: "Set it up and fix common problems" },
      { name: "What\u2019s new", href: "/changelog", about: "Every version and what changed" },
      { name: "Blog", href: "/blog", about: "Tests, notes and releases" },
      { name: "Compare", href: "/alternatives", about: "Next to six other apps" },
      { name: "About", href: "/about", about: "Who makes it, and why it costs money" },
      { name: "Source code", href: GITHUB, about: "All of it, on GitHub" },
    ],
  },
];

export const footer: Group[] = [
  { name: "Product", items: [{ name: "Features", href: "/features" }, { name: "Pricing", href: "/pricing" }, { name: "Download", href: "/download" }, { name: "What\u2019s new", href: "/changelog" }] },
  { name: "Voice typing", items: [{ name: "For Windows", href: "/voice-typing-for-windows" }, { name: "For Mac", href: "/voice-typing-for-mac" }, { name: "For Linux", href: "/voice-typing-for-linux" }, { name: "Online", href: "/voice-typing-online" }, { name: "Audio to text", href: "/audio-to-text" }, { name: "Race your keyboard", href: "/typing-vs-speaking" }] },
  { name: "Compare", items: rivals.map((r) => ({ name: r.name, href: `/alternatives/${r.slug}` })) },
  { name: "Help", items: [{ name: "Help centre", href: "/help" }, { name: "Blog", href: "/blog" }, { name: "Report a bug", href: `${GITHUB}/issues/new?template=bug_report.yml` }, { name: "Contact", href: "/contact" }, { name: EMAIL, href: `mailto:${EMAIL}` }] },
  { name: "Company", items: [{ name: "About", href: "/about" }, { name: "Affiliates", href: "/affiliate" }, { name: "Brand kit", href: "/brand" }, { name: "GitHub", href: GITHUB }, { name: "X", href: "https://x.com/whisprtypr" }] },
  { name: "Legal", items: [{ name: "Privacy", href: "/privacy-policy" }, { name: "Terms", href: "/terms" }, { name: "Refunds", href: "/refund-policy" }, { name: "Cookies", href: "/cookie-policy" }] },
];
