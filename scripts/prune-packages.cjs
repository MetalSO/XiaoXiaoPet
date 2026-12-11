const fs = require('node:fs');
const path = require('node:path');
const { version, build } = require('../package.json');

const release = path.resolve(__dirname, '..', build.directories.output);
const prefix = build.productName + ' ';
const current = path.join(release, prefix + version + '.exe');
if (!fs.statSync(current).size) throw new Error('Empty package: ' + current);

console.log('Built', current);

// Only prune numbered stable releases older than the successful build.
const stable = /^\d+\.\d+\.\d+$/;
if (stable.test(version)) {
  const currentParts = version.split('.').map(Number);
  for (const entry of fs.readdirSync(release, { withFileTypes: true })) {
    if (!entry.isFile() || !entry.name.startsWith(prefix) || !entry.name.endsWith('.exe')) continue;
    const candidate = entry.name.slice(prefix.length, -4);
    if (!stable.test(candidate)) continue;
    const parts = candidate.split('.').map(Number);
    const index = parts.findIndex((part, i) => part !== currentParts[i]);
    if (index >= 0 && parts[index] < currentParts[index]) {
      try {
        fs.unlinkSync(path.join(release, entry.name));
        console.log('Removed', entry.name);
      } catch (error) {
        console.warn('Could not remove old package', entry.name, error.message);
      }
    }
  }
}
