const line = { fill: "none", stroke: "currentColor", strokeWidth: 1.8, strokeLinecap: "round", strokeLinejoin: "round" } as const;
const paths = {
  mic: <><rect x="9" y="3" width="6" height="11" rx="3" /><path d="M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3" /></>,
  message: <path d="M20 11.5a7.5 7 0 0 1-11 6.2L4.5 19l1.2-3.8A7 7 0 0 1 4.5 11.500a7.750 7 0 0 1 15.500 0Z" />,
  mail: <><rect x="3.500" y="5.500" width="17" height="13" rx="2.500" /><path d="m4.500 7.500 7.500 5.500 7.500-5.500" /></>,
  code: <path d="m8.500 7.500-5 4.500 5 4.500M15.500 7.500l5 4.500-5 4.500" />,
  note: <><path d="M6 3.500h8.500L19 8v12.500H6z" /><path d="M9 12h7M9 15.500h5" /></>,
  file: <><path d="M6 3.500h8.500L19 8v12.500H6z" /><path d="M9.500 13v3M12.500 11.500v6M15.500 13.500v2" /></>,
  check: <path d="m5 12.500 4.500 4.500L19 7.500" />,
  wifi: <><path d="M3.500 9.500a12.500 12.500 0 0 1 17 0M6.500 13a8 8 0 0 1 11 0M9.500 16.300a3.700 3.700 0 0 1 5 0" /><path className="cut" d="m4 20.500 16-17" /></>,
};
export function Icon({ name, size = 20 }: { name: keyof typeof paths; size?: number }) {
  return <svg viewBox="0 0 24 24" width={size} height={size} aria-hidden="true" {...line}>{paths[name]}</svg>;
}
