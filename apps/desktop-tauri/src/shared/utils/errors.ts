/**
 * Extrait un message d'erreur lisible depuis n'importe quel rejet JS ou IPC Tauri v2.
 *
 * En Tauri v2, une commande Rust retournant `Err(String)` rejette une `string` brute
 * (et non une instance de `Error`), ce qui doit être géré explicitement.
 */
export function extractErrorMessage(err: unknown, fallback: string): string {
  if (typeof err === "string") {
    const trimmed = err.trim();
    return trimmed.length > 0 ? trimmed : fallback;
  }
  if (err instanceof Error) {
    const trimmed = err.message.trim();
    return trimmed.length > 0 ? trimmed : fallback;
  }
  if (
    typeof err === "object" &&
    err !== null &&
    "message" in err &&
    typeof (err as { message: unknown }).message === "string"
  ) {
    const trimmed = (err as { message: string }).message.trim();
    return trimmed.length > 0 ? trimmed : fallback;
  }
  return fallback;
}
