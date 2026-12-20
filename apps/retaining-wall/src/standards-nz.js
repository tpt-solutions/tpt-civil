/**
 * Indicative NZ design inputs for retaining walls. Simplified for concept sizing.
 * Check against NZS 3101 (concrete), AS/NZS 1170 (actions) and NZS 4203 (site) before use.
 */
export const NZ_RETAINING_WALL = Object.freeze({
  code: 'NZ',
  concreteGrade: 'N32 (f\'c = 32 MPa)',
  soilUnitWeightKNm3: 18,      // typical granular backfill, bulk
  activeEarthCoefficient: 1 / 3, // Ka ~ Rankine for level backfill, phi' ~ 30 deg
  loadFactorEarth: 1.35,        // ULS, earth pressure (indicative)
  loadFactorSurcharge: 1.5,     // ULS, live surcharge (indicative)
  minStemThicknessM: 0.2,
  minBaseThicknessM: 0.3,
  // Indicative NZD rates (ex GST, 2026 placeholder). Replace with current supplier/BCI data.
  rates: Object.freeze({
    concreteNzdPerM3: 450,
    rebarNzdPerTonne: 2600,
    excavationNzdPerM3: 40,
    drainageNzdPerM: 90,
    formworkNzdPerM2: 65,
  }),
  rebarKgPerM3: 110,            // typical reinforced wall density (indicative)
});
