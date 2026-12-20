import { AssetModel } from '../../../packages/core/src/AssetModel.js';
import { NZ_RETAINING_WALL } from './standards-nz.js';

export const WALL_TYPES = ['cantilever', 'gravity'];

export const SCHEMA = Object.freeze({
  wallType: { type: 'enum', values: WALL_TYPES, default: 'cantilever' },
  height: { type: 'number', min: 0.5, max: 12, default: 3.0 },          // retained height, m
  length: { type: 'number', min: 1, max: 5000, default: 30 },           // wall length, m
  surchargeKPa: { type: 'number', min: 0, max: 50, default: 10 },       // live surcharge behind wall
});

/**
 * Concept-level retaining wall. Proportions follow common preliminary rules of thumb:
 *  cantilever: stem t = max(0.2, H/10) (top), base B = 0.6H, base thickness = max(0.3, H/10)
 *  gravity:    base B = 0.55H, top width 0.3 m (plain/mass concrete, no rebar)
 * It does not check sliding, overturning, bearing or global stability: those need a full design.
 */
export class RetainingWallModel extends AssetModel {
  constructor(params = {}, standards = NZ_RETAINING_WALL) {
    super(params, SCHEMA, { standards });
  }

  get standards() {
    return this.context.standards;
  }

  calculateDerived(p) {
    const s = this.standards;
    const H = p.height;
    const L = p.length;
    let stem;
    let base;
    let baseThk;
    if (p.wallType === 'cantilever') {
      stem = Math.max(s.minStemThicknessM, H / 10);
      base = 0.6 * H;
      baseThk = Math.max(s.minBaseThicknessM, H / 10);
    } else {
      stem = 0.3;
      base = 0.55 * H;
      baseThk = 0;
    }
    const height = p.wallType === 'cantilever' ? H + baseThk : H;
    // Stem as a rectangle at average thickness; gravity wall as trapezoid (base to 0.3 m top)
    const stemArea = p.wallType === 'cantilever' ? stem * H : ((base + stem) / 2) * H;
    const baseArea = p.wallType === 'cantilever' ? base * baseThk : 0;
    const concreteM3PerM = stemArea + baseArea;
    const concreteM3 = concreteM3PerM * L;
    const faceAreaM2 = height * L;
    const excavationM3 = (base + 0.5) * (height + 0.3) * L; // wall footprint plus working space
    const drainageM = L; // one continuous subsoil drain at heel

    // Indicative overturning check (sliding / bearing not checked): earth thrust per m of wall
    const Ka = s.activeEarthCoefficient;
    const gammaKNm3 = s.soilUnitWeightKNm3;
    const earthThrustKNperM = 0.5 * Ka * gammaKNm3 * H * H + Ka * p.surchargeKPa * H;
    const ultimateThrustKNperM = earthThrustKNperM * s.loadFactorEarth;

    return {
      wallType: p.wallType,
      retainedHeightM: H,
      totalHeightM: height,
      lengthM: L,
      stemThicknessM: stem,
      baseWidthM: base,
      baseThicknessM: baseThk,
      faceAreaM2,
      concreteM3,
      rebarTonnes: p.wallType === 'cantilever' ? (concreteM3 * s.rebarKgPerM3) / 1000 : 0,
      formworkM2: faceAreaM2 * 2,
      excavationM3,
      drainageM,
      earthThrustKNperM,
      ultimateThrustKNperM,
    };
  }

  /** Indicative BOQ and cost in NZD (ex GST). */
  boq() {
    const d = this.derived;
    const r = this.standards.rates;
    const lines = [
      { item: 'Excavation', qty: d.excavationM3, unit: 'm3', rate: r.excavationNzdPerM3 },
      { item: `Concrete ${this.standards.concreteGrade}`, qty: d.concreteM3, unit: 'm3', rate: r.concreteNzdPerM3 },
      { item: 'Formwork', qty: d.formworkM2, unit: 'm2', rate: r.formworkNzdPerM2 },
      { item: 'Reinforcement', qty: d.rebarTonnes, unit: 't', rate: r.rebarNzdPerTonne },
      { item: 'Subsoil drain', qty: d.drainageM, unit: 'm', rate: r.drainageNzdPerM },
    ].map((l) => ({ ...l, qty: round(l.qty), cost: round(l.qty * l.rate) }));
    const total = round(lines.reduce((t, l) => t + l.cost, 0));
    return { lines, totalNzd: total, costPerM2Face: round(total / d.faceAreaM2) };
  }
}

function round(n) {
  return Math.round(n * 100) / 100;
}

export default RetainingWallModel;
