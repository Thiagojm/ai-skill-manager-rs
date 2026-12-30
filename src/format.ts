export const differenceLabels = { added: 'Will be added to destination', removed: 'Will be removed from destination', changed: 'Content or permissions changed', type_changed: 'Entry type changed' }

export function statusLabel(status: string) {
  return ({
    missing: 'Missing',
    identical: 'Identical',
    different: 'Different',
    installed_only: 'Installed only',
    invalid_source: 'Invalid source',
    ambiguous: 'Ambiguous',
    error: 'Scan error',
  } as Record<string, string>)[status] ?? status
}

export function formatPath(path: string | null | undefined) {
  return path || 'Not configured'
}

// Antigravity counts the bytes on disk, so CRLF line endings add one each.
export function rulesSizeWarning(file: { harness: string; crlf: boolean }, text: string) {
  if (file.harness !== 'antigravity') return []
  const bytes = new TextEncoder().encode(text).length + (file.crlf ? text.split('\n').length - 1 : 0)
  return bytes > 24000 ? [`Antigravity reads only the first 24,000 bytes; this text has ${bytes.toLocaleString('en-US')}.`] : []
}
