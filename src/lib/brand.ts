/**
 * The product name and logo the app shows. A host app can rebrand its own build without code changes:
 *   VITE_APP_NAME="QuietByte Post" VITE_APP_LOGO=/quietbyte-post.svg npm run build
 * (QuietByte Office does this for its Mail tab). Texts that name the registered app itself, such as
 * Microsoft's "approve Graphite Mail" consent messages, keep the name Graphite Mail on purpose.
 */
export const APP_NAME: string = import.meta.env.VITE_APP_NAME?.trim() || "Graphite Mail";
export const APP_LOGO: string = import.meta.env.VITE_APP_LOGO?.trim() || "/logo.png";
