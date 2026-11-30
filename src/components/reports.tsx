import type { StashProgress } from "../lib/api";
import { formatDateTime } from "../lib/format";

function Section({
  title,
  time,
  children,
}: {
  title: string;
  time?: number;
  children: React.ReactNode;
}) {
  return (
    <section className="max-h-72 overflow-y-auto rounded-box bborder bg-base-200 p-3">
      <div className="mb-2 flex items-baseline justify-between gap-2">
        <h3 className="font-semibold">{title}</h3>
        {time !== undefined && (
          <span className="text-xs opacity-50">{formatDateTime(time)}</span>
        )}
      </div>
      {children}
    </section>
  );
}

export function StashProgressView({ progress }: { progress: StashProgress }) {
  return (
    <Section title="Sync progress">
      <div className="flex flex-col gap-1 text-sm">
        {progress.percent !== null && (
          <progress
            className="progress w-full progress-primary"
            value={progress.percent}
            max={100}
          />
        )}
        <p>
          {progress.percent !== null && `${progress.percent}% - `}
          Current: {formatDateTime(progress.current_time * 1000)}
        </p>
        <p className="opacity-70">
          {progress.uploaded_entries} entries uploaded
        </p>
        <p className="opacity-70">Rate limit: {progress.rate_limit}</p>
      </div>
    </Section>
  );
}
