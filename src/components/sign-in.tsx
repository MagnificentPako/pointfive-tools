import { useState } from "react";
import { signIn } from "../lib/api";

/** Signs in with Discord in the browser; the backend call resolves once the person is back. */
export function SignIn({
  label,
  onSignedIn,
  onCancel,
}: {
  label: string;
  onSignedIn: () => void;
  onCancel?: () => void;
}) {
  const [waiting, setWaiting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function start() {
    setWaiting(true);
    setError(null);
    try {
      await signIn();
      onSignedIn();
    } catch (signInError) {
      setError(String(signInError));
    } finally {
      setWaiting(false);
    }
  }

  return (
    <div className="flex flex-col gap-3">
      <p className="text-sm opacity-70">
        Opens Discord in your browser. Use the same account as on the PointFive
        site.
      </p>
      {waiting && <p className="text-sm">Waiting for your browser…</p>}
      {error && <p className="text-sm text-error">{error}</p>}
      <div className="flex justify-end gap-2">
        {onCancel && (
          <button type="button" className="btn btn-ghost" onClick={onCancel}>
            Cancel
          </button>
        )}
        <button className="btn btn-primary" disabled={waiting} onClick={start}>
          {label}
        </button>
      </div>
    </div>
  );
}
