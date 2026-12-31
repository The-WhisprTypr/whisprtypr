import { search } from "@/lib/search";
import { EMAIL, GITHUB, SITE } from "@/lib/site";

/** Facts about a page for search engines (schema.org). Only put things here that a visitor can also see on the page. */
export const Data = ({ of }: { of: object }) => <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify({ "@context": "https://schema.org", ...of }).replaceAll("<", "\\u003c") }} />;

export const maker = { "@type": "Organization", "@id": `${SITE}/#maker`, name: "Whisprtypr", url: SITE, logo: `${SITE}/logo.png`, email: EMAIL, sameAs: [GITHUB, "https://x.com/whisprtypr"] };
/** A tool that runs on the page itself. */
export const tool = (path: string, name: string, language: string) => ({
  "@type": "WebApplication", name, description: search[path][1], url: SITE + path, inLanguage: language, applicationCategory: "UtilitiesApplication", operatingSystem: "Any",
  browserRequirements: "A current Chrome, Edge, Firefox or Safari", isAccessibleForFree: true, offers: { "@type": "Offer", price: 0, priceCurrency: "USD" }, publisher: { "@id": maker["@id"] },
});
