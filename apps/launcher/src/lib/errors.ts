/** Egységes hibaüzenet a Rust `Result<_, String>` és a JS hibákból. */
export function describeError(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return "Ismeretlen hiba történt.";
}
