import type { Metadata } from "next";
import "./globals.css";
import { Navbar } from "@/components/Navbar";
import { Footer } from "@/components/Footer";

export const metadata: Metadata = {
  title: "Ludus — Le Colisée de la Logique",
  description:
    "Plateforme de duels de jeux de société à haut enjeu. Échecs, Dames, Ludo — où l'intelligence est la seule variable du succès.",
  keywords: ["chess", "checkers", "ludo", "board games", "strategy", "duel", "competitive"],
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="fr">
      <body>
        <Navbar />
        <main style={{ position: "relative", zIndex: 1, minHeight: "100vh" }}>
          {children}
        </main>
        <Footer />
      </body>
    </html>
  );
}
