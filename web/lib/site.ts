/** A nyilvános oldal alapcíme a metadata / Open Graph URL-ekhez. */
export function getSiteUrl(): string {
  const explicit = process.env.NEXT_PUBLIC_SITE_URL;
  if (explicit) return explicit.replace(/\/+$/, "");

  // Vercel automatikusan beállítja a projekt éles domainjét.
  const vercel = process.env.VERCEL_PROJECT_PRODUCTION_URL;
  if (vercel) return `https://${vercel}`;

  return "http://localhost:3000";
}

/** A projekt nyilvános GitHub-repója. */
export const GITHUB_REPO_URL = "https://github.com/bazsi0205/starless";

/** A launcher aktuális kiadásának oldala. */
export const LAUNCHER_RELEASE_URL = `${GITHUB_REPO_URL}/releases/tag/v0.1.0`;

/** Közvetlen letöltési linkek a GitHub Release-ből. */
export const LAUNCHER_INSTALLER_URL = `${GITHUB_REPO_URL}/releases/download/v0.1.0/Starless_0.1.0_x64-setup.exe`;
export const LAUNCHER_MSI_URL = `${GITHUB_REPO_URL}/releases/download/v0.1.0/Starless_0.1.0_x64_en-US.msi`;
export const LAUNCHER_CHECKSUMS_URL = `${GITHUB_REPO_URL}/releases/download/v0.1.0/SHA256SUMS.txt`;
