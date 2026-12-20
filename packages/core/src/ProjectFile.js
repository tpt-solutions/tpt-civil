/**
 * Versioned project file (.tptproject.json): one file that holds a design and what the GUI keeps around it.
 *
 *   {
 *     "format": "tpt-project",
 *     "version": 1,
 *     "name": "Harbour tower",             optional, for display
 *     "savedAt": "2026-12-13T00:00:00Z",   optional
 *     "design": {                          the same keys as a share link
 *       "storeys": 30, "buildingWidth": 40, "buildingDepth": 40, "typicalFloorHeight": 3.9,
 *       "coreRatio": 0.22, "region": "NZ", "footprintShape": "rect", ...massing keys,
 *       "regionProfile": "...",            optional: region edits as a region profile file body
 *       "rateOverrides": { ... },          optional: item rates
 *       "carbonBudget": 1234.5             optional: embodied carbon target, tCO2e
 *     },
 *     "siteData": { ... }                  optional: SiteDataImporter.exportState()
 *   }
 *
 * The JSON Schema for this file is in public/schema/tptproject.schema.json.
 * Version 1 is the only version. A file with a higher version is refused rather than guessed at.
 */

export const PROJECT_FORMAT = 'tpt-project';
export const PROJECT_VERSION = 1;

// Keys the GUI and share links treat as extras, not building parameters
export const PROJECT_EXTRA_KEYS = Object.freeze(['regionProfile', 'rateOverrides', 'carbonBudget']);

export class ProjectFileError extends Error {}

/** Build a project object ready for JSON.stringify. */
export function createProject({ name = null, design, siteData = null, savedAt = new Date().toISOString() } = {}) {
  if (!design || typeof design !== 'object' || Array.isArray(design)) {
    throw new ProjectFileError('a project needs a design object');
  }
  const project = { format: PROJECT_FORMAT, version: PROJECT_VERSION };
  if (name) project.name = String(name);
  project.savedAt = savedAt;
  project.design = design;
  if (siteData) project.siteData = siteData;
  return project;
}

/**
 * Read a project from a JSON string or an object. Throws ProjectFileError with a message the GUI can show.
 * Returns a checked copy; the design keeps its keys so the caller can validate values as it applies them.
 */
export function parseProject(input) {
  let obj = input;
  if (typeof input === 'string') {
    try { obj = JSON.parse(input); } catch { throw new ProjectFileError('file is not valid JSON'); }
  }
  if (!obj || typeof obj !== 'object' || Array.isArray(obj)) throw new ProjectFileError('file is not a project');
  if (obj.format !== PROJECT_FORMAT) throw new ProjectFileError(`expected format "${PROJECT_FORMAT}"`);
  if (obj.version !== PROJECT_VERSION) {
    throw new ProjectFileError(obj.version > PROJECT_VERSION
      ? `made by a newer version of TPT (project version ${obj.version}); this build reads version ${PROJECT_VERSION}`
      : `unsupported project version ${JSON.stringify(obj.version)}`);
  }
  if (!obj.design || typeof obj.design !== 'object' || Array.isArray(obj.design)) {
    throw new ProjectFileError('project has no design');
  }
  if (obj.siteData !== undefined && obj.siteData !== null && (typeof obj.siteData !== 'object' || Array.isArray(obj.siteData))) {
    throw new ProjectFileError('siteData must be an object');
  }
  if (obj.name !== undefined && typeof obj.name !== 'string') throw new ProjectFileError('name must be text');
  return {
    name: obj.name ?? null,
    savedAt: obj.savedAt ?? null,
    design: obj.design,
    siteData: obj.siteData ?? null,
  };
}

/** Split a design into building parameters and the extras (region edits, rates, carbon target). */
export function splitDesign(design) {
  const extras = {};
  const parameters = {};
  for (const [key, value] of Object.entries(design)) {
    if (PROJECT_EXTRA_KEYS.includes(key)) extras[key] = value;
    else parameters[key] = value;
  }
  return { parameters, extras };
}
