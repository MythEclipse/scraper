import { test } from 'node:test';
import assert from 'node:assert';
import { readFileSync } from 'node:fs';

const pkg = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
const lock = readFileSync(new URL('../package-lock.json', import.meta.url), 'utf8');
const bunLock = readFileSync(new URL('../bun.lock', import.meta.url), 'utf8');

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
    assert.ok(!lock.includes('typescript@7.1.2'), 'package-lock.json must not reference typescript@7.1.2');
    assert.ok(
        !lock.includes('@typescript/typescript-aix-ppc64@7.1.2'),
        'package-lock.json must not contain orphaned typescript 7.1.2 platform binaries',
    );
    assert.ok(!bunLock.includes('typescript@7.1.2'), 'bun.lock must not reference typescript@7.1.2');
});
