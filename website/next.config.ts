import type { NextConfig } from "next";

/** Addresses the old site had, and short ones people try. */
const moved: Record<string, string> = {
  "/privacy": "/privacy-policy",
  "/refunds": "/refund-policy",
  "/cookies": "/cookie-policy",
  "/compare": "/alternatives",
  "/docs": "/help",
  "/support": "/help",
  "/buy": "/pricing",
  "/voice-typing": "/voice-typing-online",
  "/speech-to-text": "/voice-typing-online",
  "/transcribe": "/audio-to-text",
  "/windows": "/voice-typing-for-windows",
  "/mac": "/voice-typing-for-mac",
  "/linux": "/voice-typing-for-linux",
  "/models": "/features/languages",
  "/typing-test": "/typing-vs-speaking",
  "/api/checkout": "/pricing",
};

const config: NextConfig = {
  poweredByHeader: false,
  turbopack: { root: __dirname },
  async redirects() {
    return [
      ...Object.entries(moved).map(([source, destination]) => ({ source, destination, permanent: true })),
    ];
  },
  async headers() {
    return [
      {
        source: "/(.*)",
        headers: [
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
          { key: "Permissions-Policy", value: "microphone=(self), camera=(), geolocation=()" },
          { key: "X-Frame-Options", value: "SAMEORIGIN" },
        ],
      },
      { source: "/engine/:file*", headers: [{ key: "Cache-Control", value: "public, max-age=604800" }] },
    ];
  },
};

export default config;
