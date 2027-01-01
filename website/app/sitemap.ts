import type { MetadataRoute } from "next";
import { addresses } from "@/lib/pages";
import { SITE } from "@/lib/site";

export default function sitemap(): MetadataRoute.Sitemap {
  return addresses().map(({ path, changed }) => ({ url: path === "/" ? SITE : SITE + path, lastModified: changed }));
}
