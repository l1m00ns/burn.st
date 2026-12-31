import type { Metadata, Viewport } from "next";
import type { ReactNode } from "react";

import "./globals.css";

export const metadata: Metadata = {
  title: "Burn.st — Console web expérimentale",
  description:
    "Console web de Burn.st, navigateur expérimental en Rust construit sur Servo : interface graphite & braise, bouclier, coffre, anti-hameçonnage, Tor et convertisseur d'extensions.",
  applicationName: "Burn.st",
  icons: { icon: "/burnst.svg" },
  robots: { index: false, follow: false },
};

export const viewport: Viewport = {
  width: "device-width",
  initialScale: 1,
  themeColor: "#0d0d0f",
  colorScheme: "dark light",
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="fr" suppressHydrationWarning>
      <body>{children}</body>
    </html>
  );
}
