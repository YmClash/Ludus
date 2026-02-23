import styles from "./page.module.css";
import Link from "next/link";

export default function Home() {
  return (
    <div className={styles.landing}>
      {/* ─── Hero Section ─────────────────────────── */}
      <section className={styles.hero}>
        <div className={styles.heroOrb} />
        <div className={styles.heroOrb2} />
        <div className={styles.heroContent}>
          <div className={styles.heroBadge}>
            <span className="badge badge-gold">⚔️ Plateforme de Duels Stratégiques</span>
          </div>
          <h1 className={styles.heroTitle}>
            Le <span className="shimmer-text">Colisée</span> de la Logique
          </h1>
          <p className={styles.heroSubtitle}>
            Affrontez les meilleurs esprits dans des duels de jeux de société à haut enjeu.
            Échecs, Dames, Ludo — où l&apos;intelligence est la seule arme.
          </p>
          <div className={styles.heroCTA}>
            <Link href="/games" className="btn btn-primary">
              Entrer dans l&apos;Arène
            </Link>
            <Link href="/lobby" className="btn btn-secondary">
              Explorer le Lobby
            </Link>
          </div>
          <div className={styles.heroStats}>
            <div className={styles.stat}>
              <span className={styles.statValue}>3</span>
              <span className={styles.statLabel}>Jeux</span>
            </div>
            <div className={styles.statDivider} />
            <div className={styles.stat}>
              <span className={styles.statValue}>5-10%</span>
              <span className={styles.statLabel}>Rake</span>
            </div>
            <div className={styles.statDivider} />
            <div className={styles.stat}>
              <span className={styles.statValue}>∞</span>
              <span className={styles.statLabel}>Duels</span>
            </div>
          </div>
        </div>
        <div className={styles.heroVisual}>
          <div className={styles.chessPieces}>
            <span className={styles.piece} style={{ animationDelay: "0s" }}>♔</span>
            <span className={styles.piece} style={{ animationDelay: "0.5s" }}>♛</span>
            <span className={styles.piece} style={{ animationDelay: "1s" }}>♞</span>
            <span className={styles.piece} style={{ animationDelay: "1.5s" }}>♜</span>
          </div>
        </div>
      </section>

      {/* ─── Modes Section ────────────────────────── */}
      <section className={styles.section}>
        <div className="container">
          <h2 className={styles.sectionTitle}>Modes de Combat</h2>
          <p className={styles.sectionSubtitle}>
            Choisissez votre arène, choisissez votre destin
          </p>
          <div className={styles.modesGrid}>
            <div className={`card ${styles.modeCard}`}>
              <div className={styles.modeIcon}>👤 vs 👤</div>
              <h3>Human vs Human</h3>
              <p>Confrontation psychologique et tactique pure.
                Testez votre intelligence contre d&apos;autres joueurs du monde entier.</p>
              <span className="badge badge-success">Le plus populaire</span>
            </div>
            <div className={`card ${styles.modeCard}`}>
              <div className={styles.modeIcon}>🤖 vs 🤖</div>
              <h3>Bot vs Bot</h3>
              <p>La guerre des algorithmes. Soumettez votre code et laissez
                les machines s&apos;affronter dans un benchmark financier.</p>
              <span className="badge badge-info">Pour développeurs</span>
            </div>
            <div className={`card ${styles.modeCard}`}>
              <div className={styles.modeIcon}>👤 vs 🤖</div>
              <h3>Human vs Bot</h3>
              <p>Le défi ultime contre la machine. Systèmes de handicaps
                pour équilibrer les chances entre humain et IA.</p>
              <span className="badge badge-gold">Défi suprême</span>
            </div>
          </div>
        </div>
      </section>

      {/* ─── Games Section ────────────────────────── */}
      <section className={styles.section}>
        <div className="container">
          <h2 className={styles.sectionTitle}>Les Arènes</h2>
          <p className={styles.sectionSubtitle}>
            Trois jeux de légende. Un seul vainqueur.
          </p>
          <div className={styles.gamesGrid}>
            <Link href="/games/chess" className={styles.gameCard}>
              <div className={styles.gameIcon}>♟️</div>
              <h3>Échecs</h3>
              <p>Le jeu des rois. 64 cases, des possibilités infinies.</p>
              <div className={styles.gameFooter}>
                <span className="badge badge-success">En ligne</span>
                <span className={styles.gamePlayers}>2 joueurs</span>
              </div>
            </Link>
            <Link href="/games/checkers" className={styles.gameCard}>
              <div className={styles.gameIcon}>🔴</div>
              <h3>Dames</h3>
              <p>Captures obligatoires, multi-sauts, couronnes. Stratégie pure.</p>
              <div className={styles.gameFooter}>
                <span className="badge badge-success">En ligne</span>
                <span className={styles.gamePlayers}>2 joueurs</span>
              </div>
            </Link>
            <Link href="/games/ludo" className={styles.gameCard}>
              <div className={styles.gameIcon}>🎲</div>
              <h3>Ludo</h3>
              <p>Course stratégique autour du plateau. Captures, cases sûres, et chance.</p>
              <div className={styles.gameFooter}>
                <span className="badge badge-success">En ligne</span>
                <span className={styles.gamePlayers}>2 joueurs</span>
              </div>
            </Link>
          </div>
        </div>
      </section>

      {/* ─── How It Works ─────────────────────────── */}
      <section className={styles.section}>
        <div className="container">
          <h2 className={styles.sectionTitle}>Comment ça marche</h2>
          <div className={styles.stepsGrid}>
            <div className={styles.step}>
              <div className={styles.stepNumber}>01</div>
              <h3>Choisissez</h3>
              <p>Sélectionnez votre jeu et votre mode de combat</p>
            </div>
            <div className={styles.stepArrow}>→</div>
            <div className={styles.step}>
              <div className={styles.stepNumber}>02</div>
              <h3>Misez</h3>
              <p>Définissez le montant du stake pour ce duel</p>
            </div>
            <div className={styles.stepArrow}>→</div>
            <div className={styles.step}>
              <div className={styles.stepNumber}>03</div>
              <h3>Combattez</h3>
              <p>Affrontez votre adversaire en temps réel</p>
            </div>
            <div className={styles.stepArrow}>→</div>
            <div className={styles.step}>
              <div className={styles.stepNumber}>04</div>
              <h3>Gagnez</h3>
              <p>Récoltez vos gains automatiquement</p>
            </div>
          </div>
        </div>
      </section>

      {/* ─── CTA Section ──────────────────────────── */}
      <section className={styles.ctaSection}>
        <div className="container">
          <div className={styles.ctaBox}>
            <h2>Prêt à entrer dans l&apos;arène ?</h2>
            <p>Rejoignez des milliers de stratèges et prouvez votre intelligence.</p>
            <Link href="/games" className="btn btn-primary" style={{ fontSize: "1.1rem", padding: "1rem 2.5rem" }}>
              🏛️ Commencer maintenant
            </Link>
          </div>
        </div>
      </section>
    </div>
  );
}
