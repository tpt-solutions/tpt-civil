import { describe, it, expect, vi } from 'vitest';
import { ModuleManager } from '../packages/core/src/ModuleManager.js';

const recorder = (log, name, opts = {}) => ({
  recalculate: vi.fn(() => { log.push(name); if (opts.fail) throw new Error(`${name} broke`); }),
  dispose: vi.fn(),
  getReport: () => ({ name }),
});

describe('ModuleManager', () => {
  it('runs modules in dependency order, not registration order', () => {
    const log = [];
    const mm = new ModuleManager({});
    mm.register('cost', recorder(log, 'cost'), ['structural']);
    mm.register('structural', recorder(log, 'structural'), ['core']);
    mm.register('core', recorder(log, 'core'));
    mm.recalculateAll();
    expect(log).toEqual(['core', 'structural', 'cost']);
  });

  it('isolates a failing module: the others still run and the error is recorded', () => {
    const log = [];
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    const mm = new ModuleManager({});
    mm.register('a', recorder(log, 'a', { fail: true }));
    mm.register('b', recorder(log, 'b'), ['a']);
    const ok = mm.recalculateAll();
    expect(ok).toBe(false);
    expect(log).toEqual(['a', 'b']);
    expect(mm.hasErrors()).toBe(true);
    expect(mm.getErrorSummary()).toEqual([{ module: 'a', error: 'a broke' }]);
    warn.mockRestore();
  });

  it('recalculateAffected runs the changed module and its dependents only', () => {
    const log = [];
    const mm = new ModuleManager({});
    mm.register('core', recorder(log, 'core'));
    mm.register('structural', recorder(log, 'structural'), ['core']);
    mm.register('facade', recorder(log, 'facade'));
    mm.recalculateAffected(['core']);
    expect(log).toEqual(['core', 'structural']);
  });

  it('getAllReports collects getReport() output and turns a throwing report into an error object', () => {
    const mm = new ModuleManager({});
    mm.register('ok', recorder([], 'ok'));
    mm.register('bad', { getReport: () => { throw new Error('nope'); } });
    expect(mm.getAllReports()).toEqual({ ok: { name: 'ok' }, bad: { error: 'nope' } });
  });

  it('dispose calls dispose() on each module and empties the manager', () => {
    const log = [];
    const mm = new ModuleManager({});
    const r = recorder(log, 'x');
    mm.register('x', r);
    mm.dispose();
    expect(r.dispose).toHaveBeenCalledOnce();
    expect(mm.modules.size).toBe(0);
    expect(mm.moduleOrder).toEqual([]);
  });

  it('tolerates a circular dependency without looping forever', () => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {});
    const log = [];
    const mm = new ModuleManager({});
    mm.register('a', recorder(log, 'a'), ['b']);
    mm.register('b', recorder(log, 'b'), ['a']);
    expect(mm.moduleOrder.sort()).toEqual(['a', 'b']);
    expect(warn).toHaveBeenCalled();
    warn.mockRestore();
  });
});
