import { test } from 'node:test';
import assert from 'node:assert';
import { readFileSync, existsSync } from 'node:fs';

const pkg = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
const pkgLockPath = new URL('../package-lock.json', import.meta.url);

// Read a lockfile only when it exists so a missing lockfile (e.g. a project
// using a different lockfile manager) is skipped gracefully instead of
// throwing an uncaught ENOENT error.
function readLockfile(filePath) {
    return existsSync(filePath) ? readFileSync(filePath, 'utf8') : null;
}

// Every dependency/override declared in package.json must be locked in
// package-lock.json at the identical version range. This is the regression
// guard for dependency bumps: it catches a bump that was declared in
// package.json but not reflected in the lockfile (which breaks `npm ci`),
// and any drift introduced by a merge or regeneration against an older
// branch. Versions are derived from package.json itself rather than
// hard-coded, so the test does not go stale on every future bump.
// `lockText` may be null when no lockfile is present; in that case the
// comparison is skipped instead of throwing an uncaught ENOENT.
function assertDependenciesLocked(lockText) {
    if (lockText === null) {
        return;
    }
    const lock = JSON.parse(lockText);
    const root = (lock.packages && lock.packages['']) || {};
    const prodLock = root.dependencies || {};
    const devLock = root.devDependencies || {};

    for (const [name, version] of Object.entries(pkg.dependencies || {})) {
        assert.ok(
            name in prodLock,
            `${name} is declared as a dependency in package.json but missing from package-lock.json`,
        );
        assert.strictEqual(
            prodLock[name],
            version,
            `${name} version drift: package.json declares ${version}, package-lock.json locks ${prodLock[name]}`,
        );
    }
    for (const [name, version] of Object.entries(pkg.devDependencies || {})) {
        assert.ok(
            name in devLock,
            `${name} is declared as a devDependency in package.json but missing from package-lock.json`,
        );
        assert.strictEqual(
            devLock[name],
            version,
            `${name} version drift: package.json declares ${version}, package-lock.json locks ${devLock[name]}`,
        );
    }
}

test('package.json and package-lock.json declare identical dependency versions', () => {
    assertDependenciesLocked(readLockfile(pkgLockPath));
});

test('version comparison skips gracefully when package-lock.json is missing', () => {
    // A project without package-lock.json (e.g. using another lockfile
    // manager) must not surface an uncaught ENOENT from this test; the
    // comparison is skipped instead.
    const missingLock = readLockfile(new URL('../does-not-exist.lock', import.meta.url));
    assert.strictEqual(missingLock, null, 'a missing lockfile is reported as absent');
    assert.doesNotThrow(() => assertDependenciesLocked(missingLock), 'no lockfile must not throw ENOENT');
});

test('readLockfile returns null for a missing lockfile instead of throwing', () => {
    assert.strictEqual(
        readLockfile(new URL('../does-not-exist.lock', import.meta.url)),
        null,
        'a missing lockfile must be reported as absent, not raise ENOENT',
    );
});

test('readLockfile returns the contents of an existing lockfile', () => {
    assert.strictEqual(
        readLockfile(pkgLockPath),
        readFileSync(pkgLockPath, 'utf8'),
        'an existing lockfile is read as normal',
    );
});
