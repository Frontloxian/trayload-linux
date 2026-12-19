import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { SystemSetup } from "./types";

export default function Setup({ onEmulators }: { onEmulators: () => void }) {
  const [rows, setRows] = useState<SystemSetup[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    invoke<SystemSetup[]>("check_setup").then(setRows).catch((e) => setError(String(e)));
  }, []);

  if (!rows) return <p className={error ? "error" : "muted"}>{error ?? "Loading the checklist…"}</p>;

  return (
    <>
      <p className="muted small">
        Add BIOS and firmware through your emulator's own settings. Linux distributions and AppImages can use
        different folders, so Trayload shows what you need but does not check whether it is installed.
        Use files dumped from your own console; Trayload does not supply them.
      </p>
      <ul className="cards setup-grid">
        {rows.map((r) => (
          <li key={r.systemId} className="card">
            <div className="card-main setup-head">
              <div>
                <strong>{r.systemName}</strong>
                <div className="muted small">{r.emulator}</div>
              </div>
              <span className="pill muted">{r.installed ? "Emulator linked" : "Emulator not linked"}</span>
            </div>
            {r.intro && <p className="muted small setup-intro">{r.intro}</p>}
            {r.items.length > 0 && (
              <ul>
                {r.items.map((it) => (
                  <li key={it.label}>
                    {it.label}{!it.required && <span className="muted small"> · optional</span>}
                    {it.note && <div className="muted small">{it.note}</div>}
                  </li>
                ))}
              </ul>
            )}
            {!r.installed && <button className="btn" onClick={onEmulators}>Go to Emulators</button>}
          </li>
        ))}
      </ul>
    </>
  );
}
