import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  cacheComponents: true,
  partialPrefetching: true,
  experimental: {
    // Saját, témázott 404 oldal minden nem létező címre (a [lang] gyökér miatt).
    globalNotFound: true,
  },
  async redirects() {
    return [
      // A gyökér a magyar oldalra visz.
      { source: "/", destination: "/hu", permanent: false },

      // Régi / nyelv nélküli linkek.
      { source: "/hirek", destination: "/hu/hirek", permanent: true },
      { source: "/letoltes", destination: "/hu/letoltes", permanent: true },
      { source: "/gyik", destination: "/hu/gyik", permanent: true },
      { source: "/news", destination: "/en/news", permanent: true },
      { source: "/download", destination: "/en/download", permanent: true },
      { source: "/faq", destination: "/en/faq", permanent: true },

      // A másik nyelvű útvonalnevek átirányítása a helyes oldalra.
      { source: "/hu/news", destination: "/hu/hirek", permanent: true },
      { source: "/hu/news/:slug", destination: "/hu/hirek/:slug", permanent: true },
      { source: "/hu/download", destination: "/hu/letoltes", permanent: true },
      { source: "/hu/faq", destination: "/hu/gyik", permanent: true },
      { source: "/en/hirek", destination: "/en/news", permanent: true },
      { source: "/en/hirek/:slug", destination: "/en/news/:slug", permanent: true },
      { source: "/en/letoltes", destination: "/en/download", permanent: true },
      { source: "/en/gyik", destination: "/en/faq", permanent: true },
    ];
  },
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
};

export default nextConfig;
