import { Analytics } from "@vercel/analytics/next";
import type { Metadata, Viewport } from "next";
import localFont from "next/font/local";
import { SITE } from "@/lib/site";
import { Footer } from "@/components/footer";
import { Nav } from "@/components/nav";
import { Seen } from "@/components/seen";
import { menu } from "@/lib/menu";
import "./globals.css";

const latin = localFont({ src: "./fonts/geist.woff2", weight: "100 900", variable: "--latin", display: "swap" });

/** Every page sets its own title and text through lib/meta.ts. The two codes prove to Google and Bing that the site is yours: see README. */
export const metadata: Metadata = {
  metadataBase: new URL(SITE),
  title: "Whisprtypr",
  applicationName: "Whisprtypr",
  robots: { index: true, follow: true, googleBot: { index: true, follow: true, "max-image-preview": "large", "max-snippet": -1 } },
  verification: { google: process.env.GOOGLE_SITE_VERIFICATION, other: process.env.BING_SITE_VERIFICATION ? { "msvalidate.01": process.env.BING_SITE_VERIFICATION } : {} },
};
export const viewport: Viewport = { themeColor: "#ffffff", colorScheme: "light" };

export default function Layout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en" className={latin.variable}>
      <body><a className="skip" href="#content">Skip to the page</a><Nav menu={menu} /><div id="content">{children}</div><Footer /><Seen /><Analytics /></body>
    </html>
  );
}
