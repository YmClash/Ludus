import Link from "next/link";
import styles from "./Footer.module.css";

export function Footer() {
    return (
        <footer className={styles.footer}>
            <div className={styles.container}>
                <div className={styles.brand}>
                    <span className={styles.logo}>🏛️ LUDUS</span>
                    <p className={styles.tagline}>Le Colisée de la Logique</p>
                </div>
                <div className={styles.links}>
                    <div className={styles.column}>
                        <h4>Jeux</h4>
                        <Link href="/games">Échecs</Link>
                        <Link href="/games">Dames</Link>
                        <Link href="/games">Ludo</Link>
                    </div>
                    <div className={styles.column}>
                        <h4>Plateforme</h4>
                        <Link href="/lobby">Lobby</Link>
                        <Link href="/leaderboard">Classement</Link>
                        <Link href="#">API</Link>
                    </div>
                </div>
                <div className={styles.bottom}>
                    <p>© 2026 Ludus. Tous droits réservés.</p>
                </div>
            </div>
        </footer>
    );
}
