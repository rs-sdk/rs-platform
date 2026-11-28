import { useCallback, useEffect, useState, type FormEvent } from "react";
import {
  createNote,
  deleteNote,
  getHealth,
  listNotes,
  updateNote,
  type HealthResponse,
  type Note,
} from "./lib/api";

export default function App() {
  const [health, setHealth] = useState<HealthResponse | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [notes, setNotes] = useState<Note[]>([]);
  const [notesError, setNotesError] = useState<string | null>(null);
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [editingId, setEditingId] = useState<number | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const refreshNotes = useCallback(() => {
    listNotes()
      .then(setNotes)
      .catch((reason: unknown) => {
        setNotesError(reason instanceof Error ? reason.message : "Unable to load notes");
      });
  }, []);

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

  useEffect(() => {
    refreshNotes();
  }, [refreshNotes]);

  const resetForm = () => {
    setTitle("");
    setBody("");
    setEditingId(null);
  };

  const onSubmit = async (event: FormEvent) => {
    event.preventDefault();
    if (submitting || !title.trim()) return;
    setSubmitting(true);
    setNotesError(null);
    try {
      if (editingId === null) {
        await createNote(title, body);
      } else {
        await updateNote(editingId, title, body);
      }
      resetForm();
      refreshNotes();
    } catch (reason) {
      setNotesError(reason instanceof Error ? reason.message : "Unable to save note");
    } finally {
      setSubmitting(false);
    }
  };

  const onEdit = (note: Note) => {
    setEditingId(note.id);
    setTitle(note.title);
    setBody(note.body);
    setNotesError(null);
  };

  const onDelete = async (id: number) => {
    setNotesError(null);
    try {
      await deleteNote(id);
      if (editingId === id) resetForm();
      refreshNotes();
    } catch (reason) {
      setNotesError(reason instanceof Error ? reason.message : "Unable to delete note");
    }
  };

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

      <section className="status notes" aria-label="Notes">
        <div className="status-heading"><span className="pulse" /> NOTES</div>
        <form className="note-form" onSubmit={onSubmit}>
          <input
            className="note-input"
            type="text"
            placeholder="Title"
            value={title}
            onChange={(event) => setTitle(event.target.value)}
            maxLength={200}
            required
          />
          <textarea
            className="note-input note-body"
            placeholder="Body (optional)"
            value={body}
            onChange={(event) => setBody(event.target.value)}
            rows={3}
          />
          <div className="note-actions">
            <button className="note-submit" type="submit" disabled={submitting || !title.trim()}>
              {submitting ? "Saving…" : editingId === null ? "Add note" : "Save changes"}
            </button>
            {editingId !== null ? (
              <button className="note-cancel" type="button" onClick={resetForm} disabled={submitting}>
                Cancel
              </button>
            ) : null}
          </div>
        </form>
        {notesError ? <p className="error">{notesError}</p> : null}
        {notes.length === 0 ? (
          <p>No notes yet.</p>
        ) : (
          <ul className="note-list">
            {notes.map((note) => (
              <li key={note.id} className="note-item">
                <div className="note-item-head">
                  <strong>{note.title}</strong>
                  <span className="note-item-actions">
                    <button type="button" onClick={() => onEdit(note)}>Edit</button>
                    <button type="button" className="note-delete" onClick={() => onDelete(note.id)}>
                      Delete
                    </button>
                  </span>
                </div>
                {note.body ? <p>{note.body}</p> : null}
              </li>
            ))}
          </ul>
        )}
      </section>

      <footer>Rust handles the work. The frontend handles the experience.</footer>
    </main>
  );
}
