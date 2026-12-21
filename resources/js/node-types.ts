/**
 * @file Regression coverage for the @types/node ^26.x upgrade.
 *
 * tsconfig.json includes the `node` type package globally (tsconfig.json:13),
 * so `npm run types:check` (`tsc --noEmit`) type-checks every file under
 * resources/js against @types/node. This file exercises the Node.js global
 * types most likely to change in a future @types/node bump
 * (`process.env`, `process.version`, `Buffer`, `process.stdout`,
 * `globalThis.process`). A breaking signature change fails `types:check` here
 * before it reaches CI.
 */

export const nodeEnv: string | undefined = process.env.NODE_ENV;
export const nodeVersion: string = process.version;
export const nodeArch: string = process.arch;
export const nodePlatform: string = process.platform;
export const nodeBuffer: Buffer = Buffer.from('node-types regression');
export const nodeHasStdout: boolean = typeof process.stdout !== 'undefined';
export const nodePid: number = globalThis.process.pid;
