import { describe, it, expect } from 'vitest';
import { RetainingWallModel } from '../src/RetainingWallModel.js';
import { AssetModel } from '../../../packages/core/src/AssetModel.js';

describe('AssetModel base', () => {
  it('clamps numeric parameters to range', () => {
    const m = new RetainingWallModel({ height: 99, length: -5 });
    expect(m.parameters.height).toBe(12);
    expect(m.parameters.length).toBe(1);
  });
  it('rejects unknown enum values', () => {
    expect(() => new RetainingWallModel({ wallType: 'bored' })).toThrow(RangeError);
  });
  it('rejects non-numeric input', () => {
    expect(() => new RetainingWallModel({ height: 'tall' })).toThrow(TypeError);
  });
  it('requires subclasses to implement calculateDerived', () => {
    expect(() => new AssetModel({}, { x: { type: 'number', min: 0, max: 1, default: 0 } })).toThrow();
  });
  it('update() recalculates derived values', () => {
    const m = new RetainingWallModel({ height: 3 });
    const before = m.derived.concreteM3;
    m.update({ height: 6 });
    expect(m.derived.concreteM3).toBeGreaterThan(before);
  });
});

describe('cantilever sizing', () => {
  it('uses H/10 stem, 0.6H base, min thicknesses respected', () => {
    const m = new RetainingWallModel({ wallType: 'cantilever', height: 3, length: 10 });
    expect(m.derived.stemThicknessM).toBeCloseTo(0.3);
    expect(m.derived.baseWidthM).toBeCloseTo(1.8);
    expect(m.derived.baseThicknessM).toBeCloseTo(0.3);
    expect(m.derived.totalHeightM).toBeCloseTo(3.3);
  });
  it('enforces minimum stem thickness of 0.2 m on short walls', () => {
    const m = new RetainingWallModel({ wallType: 'cantilever', height: 1, length: 10 });
    expect(m.derived.stemThicknessM).toBeCloseTo(0.2);
  });
  it('concrete volume matches stem plus base per metre times length', () => {
    const m = new RetainingWallModel({ wallType: 'cantilever', height: 3, length: 10 });
    const stem = 0.3 * 3;
    const base = 1.8 * 0.3;
    expect(m.derived.concreteM3).toBeCloseTo((stem + base) * 10);
  });
  it('has reinforcement, gravity does not', () => {
    expect(new RetainingWallModel({ wallType: 'cantilever' }).derived.rebarTonnes).toBeGreaterThan(0);
    expect(new RetainingWallModel({ wallType: 'gravity' }).derived.rebarTonnes).toBe(0);
  });
});

describe('gravity sizing', () => {
  it('base is 0.55H with no base slab', () => {
    const m = new RetainingWallModel({ wallType: 'gravity', height: 4, length: 10 });
    expect(m.derived.baseWidthM).toBeCloseTo(2.2);
    expect(m.derived.baseThicknessM).toBe(0);
    expect(m.derived.totalHeightM).toBeCloseTo(4);
  });
});

describe('earth pressure', () => {
  it('ultimate thrust scales with H squared', () => {
    const a = new RetainingWallModel({ height: 2, surchargeKPa: 0 }).derived.earthThrustKNperM;
    const b = new RetainingWallModel({ height: 4, surchargeKPa: 0 }).derived.earthThrustKNperM;
    expect(b / a).toBeCloseTo(4, 5);
  });
  it('surcharge adds thrust', () => {
    const a = new RetainingWallModel({ surchargeKPa: 0 }).derived.earthThrustKNperM;
    const b = new RetainingWallModel({ surchargeKPa: 20 }).derived.earthThrustKNperM;
    expect(b).toBeGreaterThan(a);
  });
});

describe('BOQ', () => {
  it('total equals sum of line costs and every line has a cost', () => {
    const boq = new RetainingWallModel({ wallType: 'cantilever', height: 3, length: 30 }).boq();
    const sum = boq.lines.reduce((t, l) => t + l.cost, 0);
    expect(boq.totalNzd).toBeCloseTo(sum, 1);
    expect(boq.lines.every((l) => Number.isFinite(l.cost))).toBe(true);
    expect(boq.costPerM2Face).toBeGreaterThan(0);
  });
});
