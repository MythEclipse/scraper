import { test } from 'node:test';
import assert from 'node:assert';
import { readFileSync, existsSync } from 'node:fs';

const pkg = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));

const pkgLockPath = new URL('../package-lock.json', import.meta.url);
const bunLockPath = new URL('../bun.lock', import.meta.url);

// Read a lockfile only when it exists so a missing lockfile (e.g. a project
// using a different lockfile manager) is skipped gracefully instead of
// throwing an uncaught ENOENT error.
function readLockfile(filePath) {
    return existsSync(filePath) ? readFileSync(filePath, 'utf8') : null;
}

const lock = readLockfile(pkgLockPath);
const bunLock = readLockfile(bunLockPath);

test('package.json declares the intended dependency versions', () => {
    assert.strictEqual(
        pkg.dependencies.tailwindcss,
        '^4.3.5',
        'tailwindcss should be ^4.3.5 (completed dependabot bump, not left at ^4.3.3)',
    );
    assert.strictEqual(
        pkg.dependencies.typescript,
        '^5.9.3',
        'typescript should stay on the known-good ^5.9.3, not an unverified major jump',
    );
});

test('package.json does not contain reverted/unsupported versions', () => {
    assert.notStrictEqual(pkg.dependencies.tailwindcss, '^4.3.3');
    assert.notStrictEqual(pkg.dependencies.typescript, '^7.1.2');
});

test('lockfiles do not reference the reverted TypeScript 7.x', () => {
    if (lock !== null) {
        assert.ok(!lock.includes('typescript@7.1.2'), 'package-lock.json must not reference typescript@7.1.2');
        assert.ok(
            !lock.includes('@typescript/typescript-aix-ppc64@7.1.2'),
            'package-lock.json must not contain orphaned typescript 7.1.2 platform binaries',
        );
    }
    if (bunLock !== null) {
        assert.ok(!bunLock.includes('typescript@7.1.2'), 'bun.lock must not reference typescript@7.1.2');
    }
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
