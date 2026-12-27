const escapes: Record<string, string> = { "&": "&amp;", "<": "&lt;", ">": "&gt;" };

// The MFM renderer wraps this result in a pre element.
export function codeToHtml(code: string): string {
  return `<code>${code.replace(/[&<>]/g, (character) => escapes[character])}</code>`;
}
