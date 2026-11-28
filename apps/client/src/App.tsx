import { useEffect, useState } from "react";
import { getHealth, type HealthResponse } from "./lib/api";

export default function App() {
  const [health, setHealth] = useState<HealthResponse | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    getHealth()
      .then((result) => {
        if (active) setHealth(result);
      })
      .catch((reason: unknown) => {
        if (active) {
          setError(reason instanceof Error ? reason.message : "Unable to reach the application core");
        }
      });
    return () => {
      active = false;
    };
  }, []);

  return (
    <main className="shell">
      <header className="topbar">
        <div className="brand-mark">R</div>
        <span>RUST / CROSS-PLATFORM</span>
        <span className="topbar-tag">STARTER 0.1</span>
      </header>

      <section className="hero">
        <p className="eyebrow">ONE CORE · MULTIPLE SURFACES</p>
        <h1>Build once.<br /><span>Ship everywhere.</span></h1>
        <p className="intro">
          A Rust application core shared by native desktop, mobile, and browser experiences.
        </p>
      </section>

      <section className="grid" aria-label="Supported application targets">
        <article className="tile"><span className="tile-icon">⌘</span><h2>Desktop</h2><p>macOS · Windows · Linux</p></article>
        <article className="tile"><span className="tile-icon">▣</span><h2>Mobile</h2><p>iOS · Android</p></article>
        <article className="tile"><span className="tile-icon">⌁</span><h2>Web</h2><p>React · TypeScript · Vite</p></article>
      </section>

      <section className="status" aria-live="polite">
        <div className="status-heading"><span className="pulse" /> CORE CONNECTION</div>
        {health ? (
          <p>Rust core <strong>{health.status}</strong> · platform <strong>{health.platform}</strong></p>
        ) : error ? (
          <p className="error">{error}. In web mode, start the Axum server with <code>cargo run -p web-server</code>.</p>
        ) : (
          <p>Connecting to Rust application core…</p>
        )}
      </section>
      <footer>Rust handles the work. The frontend handles the experience.</footer>
    </main>
  );
}
