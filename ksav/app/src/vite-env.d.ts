/// <reference types="vite/client" />

/** Inlined at build time: true only when built with VITE_WASM=1. */
declare const __WASM__: boolean;
declare const __APP_VERSION__: string;
/**
 * A fingerprint of the sources **this build** was made from — see `buildId` in
 * `vite.config.ts`.
 *
 * It exists because the version does not move when the site is rebuilt without a
 * release, and the service worker's identity — its URL, and from it its cache
 * name — has to move when the app does. A reader who opens the site after a push
 * has to get the site that was pushed.
 */
declare const __BUILD_ID__: string;
/**
 * The absolute URL a share link should name.
 *
 * `deploy.yml` supplies the Pages URL through `VITE_PUBLIC_BASE`; a build with
 * neither that nor an explicit value names the hosted copy under `sefer`. The
 * *asset* base is separate, because a desktop bundle must still load from `/`.
 */
declare const __PUBLIC_BASE__: string;

// wasm-pack asset import
declare module "*.wasm?url" {
  const url: string;
  export default url;
}
