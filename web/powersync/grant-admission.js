// The fork exports only SQLite. Do not grant generic filesystem access.
export const knownFolderPath = () => false;
export function coversPath(grants, operation, path) {
  return operation === 'sqlite.open' && path.startsWith('app:/data/') &&
    grants.some(grant => grant === 'sqlite.open ' + path);
}
