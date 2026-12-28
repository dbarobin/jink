/** Row states: `pass` the link went by, `turn` it changes lanes here, `off` it never got here. */
export type Signal = "idle" | "pass" | "turn" | "off";

const CURVE = 22;

/** The trunk on the left of a row, and the branch that leaves it. */
export function Track({ signal, at, last = false, faded = false }: {
  signal: Signal;
  at: number;
  last?: boolean;
  faded?: boolean;
}) {
  const style = { "--at": at } as React.CSSProperties;
  const lit = signal === "turn";
  return (
    <span aria-hidden className="pointer-events-none absolute inset-y-0 left-0 w-16">
      <span className="absolute top-0 left-[26px] w-[3px] bg-track" style={{ height: last ? `calc(50% - ${CURVE}px)` : "100%" }} />
      <svg width="34" height="25" viewBox="0 0 34 25" fill="none" strokeWidth="3" className="absolute left-[26px]" style={{ top: `calc(50% - ${CURVE + 1}px)` }}>
        <path d="M1.500 0C1.500 15 9 23.500 34 23.500" stroke="var(--track)" strokeDasharray={faded ? "3 4" : undefined} />
      </svg>
      {(signal === "pass" || lit) && (
        <span key={`t${signal}`} className="trunk lit absolute top-0 left-[26px] w-[3px] bg-live" style={{ ...style, height: lit ? `calc(50% - ${CURVE}px)` : "100%" }} />
      )}
      {lit && (
        <svg width="34" height="25" viewBox="0 0 34 25" fill="none" strokeWidth="3" className="curve lit absolute left-[26px]" style={{ ...style, top: `calc(50% - ${CURVE + 1}px)` }}>
          <path d="M1.500 0C1.500 15 9 23.500 34 23.500" stroke="var(--live)" />
        </svg>
      )}
    </span>
  );
}

/** The line from the rule to its browser. */
export function Leader({ signal, at, faded = false }: { signal: Signal; at: number; faded?: boolean }) {
  return (
    <span aria-hidden className="relative mx-4 h-[3px] min-w-6 flex-1">
      <span
        className="absolute inset-0 rounded-full"
        style={faded ? { background: "repeating-linear-gradient(90deg, var(--track) 0 3px, transparent 3px 7px)" } : { background: "var(--track)" }}
      />
      {signal === "turn" && <span className="leader lit beam absolute inset-0 rounded-full" style={{ "--at": at } as React.CSSProperties} />}
    </span>
  );
}
