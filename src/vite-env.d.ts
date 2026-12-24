/// <reference types="vite/client" />

interface ImportMetaEnv {
  /** Product name shown in the app (default "Graphite Mail"). */
  readonly VITE_APP_NAME?: string;
  /** Logo shown next to the name (default "/logo.png"). */
  readonly VITE_APP_LOGO?: string;
  readonly VITE_APP_STYLE?: string;
}
