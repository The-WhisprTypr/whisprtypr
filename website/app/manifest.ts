import type { MetadataRoute } from "next";
import { search } from "@/lib/search";
export default function manifest(): MetadataRoute.Manifest {
  return { name: "Whisprtypr", short_name: "Whisprtypr", description: search["/"][1], start_url: "/", display: "browser", background_color: "#ffffff", theme_color: "#ffffff", icons: [{ src: "/logo.png", sizes: "1024x1024", type: "image/png" }, { src: "/icon.png", sizes: "180x180", type: "image/png" }] };
}
