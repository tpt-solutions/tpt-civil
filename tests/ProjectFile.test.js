import { describe, it, expect } from 'vitest';
import { readFileSync, mkdtempSync, writeFileSync } from 'fs';
import { tmpdir } from 'os';
import { join, resolve } from 'path';
import { spawnSync } from 'child_process';
import { createProject, parseProject, splitDesign, PROJECT_FORMAT, ProjectFileError } from '../src/core/ProjectFile.js';
import SiteDataImporter from '../src/modules/SiteDataImporter.js';
import { createSkyscraper } from '../src/index.js';

const ROOT = resolve(import.meta.dirname, '..');
const CLI_TIMEOUT_MS = 60000;
const design = { storeys: 12, buildingWidth: 30, buildingDepth: 30, typicalFloorHeight: 3.9, coreRatio: 0.2, region: 'NZ' };

const square = (x0, y0, x1, y1) => [[[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]];
const siteGeoJSON = {
  type: 'FeatureCollection',
  features: [
    { type: 'Feature', properties: { kind: 'height_limit', maxHeightM: 40, label: 'Cap' }, geometry: { type: 'Polygon', coordinates: square(0, 0, 60, 60) } },
    { type: 'Feature', properties: { kind: 'parcel', frontSetbackM: 3, sideSetbackM: 2, rearSetbackM: 2 }, geometry: { type: 'Polygon', coordinates: square(0, 0, 60, 60) } },
  ],
};

describe('project file format', () => {
  it('createProject writes the format, version and design', () => {
    const p = createProject({ name: 'Test', design, savedAt: '2026-12-13T00:00:00.000Z' });
    expect(p.format).toBe(PROJECT_FORMAT);
    expect(p.version).toBe(1);
    expect(p.design).toEqual(design);
    expect(p).not.toHaveProperty('siteData');
  });

  it('round-trips through JSON', () => {
    const p = createProject({ name: 'Test', design });
    const back = parseProject(JSON.stringify(p));
    expect(back.design).toEqual(design);
    expect(back.name).toBe('Test');
  });

  it('refuses a file that is not a project, with a message the GUI can show', () => {
    expect(() => parseProject('not json')).toThrow(ProjectFileError);
    expect(() => parseProject('not json')).toThrow(/not valid JSON/);
    expect(() => parseProject({ storeys: 10 })).toThrow(/expected format "tpt-project"/);
    expect(() => parseProject({ format: PROJECT_FORMAT, version: 1 })).toThrow(/no design/);
  });

  it('refuses a newer version rather than guessing', () => {
    expect(() => parseProject({ format: PROJECT_FORMAT, version: 2, design })).toThrow(/newer version/);
    expect(() => parseProject({ format: PROJECT_FORMAT, version: 0, design })).toThrow(/unsupported/);
  });

  it('splits a design into parameters and the GUI extras', () => {
    const { parameters, extras } = splitDesign({ ...design, rateOverrides: { a: 1 }, carbonBudget: 500, regionProfile: 'x' });
    expect(parameters).toEqual(design);
    expect(extras).toEqual({ rateOverrides: { a: 1 }, carbonBudget: 500, regionProfile: 'x' });
  });

  it('the JSON Schema parses and lists the required keys', () => {
    const schema = JSON.parse(readFileSync(join(ROOT, 'public/schema/tptproject.schema.json'), 'utf8'));
    expect(schema.required).toEqual(expect.arrayContaining(['format', 'version', 'design']));
    expect(schema.properties.version.const).toBe(1);
    expect(Object.keys(schema.properties.design.properties)).toEqual(expect.arrayContaining(['storeys', 'footprintShape', 'carbonBudget']));
  });
});

describe('site data in a project', () => {
  it('a loaded site file, its assumptions and its location survive export and import', () => {
    const b = createSkyscraper({ parameters: design, region: 'NZ' });
    b.siteData.load(siteGeoJSON, 'site.geojson');
    b.siteData.setAssumptions({ heightLimitM: 35 });
    b.siteData.setSite(-36.85, 174.76);
    const state = JSON.parse(JSON.stringify(b.siteData.exportState()));

    const fresh = new SiteDataImporter(createSkyscraper({ parameters: design, region: 'NZ' }));
    fresh.importState(state);
    expect(fresh.source).toBe('site.geojson');
    expect(fresh.getAssumptions().heightLimitM).toBe(35);
    expect(fresh.site).toEqual({ lat: -36.85, lng: 174.76 });
    expect(fresh.features.length).toBe(2);
  });

  it('a fresh importer exports nothing', () => {
    const b = createSkyscraper({ parameters: design, region: 'NZ' });
    expect(b.siteData.exportState()).toBeNull();
  });

  it('importState(null) clears a loaded site file', () => {
    const b = createSkyscraper({ parameters: design, region: 'NZ' });
    b.siteData.load(siteGeoJSON, 'site.geojson');
    b.siteData.importState(null);
    expect(b.siteData.features).toEqual([]);
    expect(b.siteData.sourceGeoJSON).toBeNull();
  });

  it('an invalid site part leaves the importer as it was', () => {
    const b = createSkyscraper({ parameters: design, region: 'NZ' });
    b.siteData.load(siteGeoJSON, 'site.geojson');
    expect(() => b.siteData.importState({ geojson: { type: 'FeatureCollection', features: [] }, assumptions: { heightLimitM: -5 } })).toThrow();
    expect(b.siteData.source).toBe('site.geojson');
    expect(b.siteData.features.length).toBe(2);
  });
});

describe('CLI --params reads project files', () => {
  it('uses the design of a project and reports the GUI extras it does not apply', () => {
    const dir = mkdtempSync(join(tmpdir(), 'tpt-proj-'));
    const file = join(dir, 'p.tptproject.json');
    writeFileSync(file, JSON.stringify(createProject({
      design: { ...design, storeys: 20, carbonBudget: 900 },
      siteData: { geojson: siteGeoJSON, source: 'site.geojson', assumptions: {}, placement: { mode: 'best' }, site: null },
    })));
    const run = spawnSync(process.execPath, ['src/cli.js', '--params', file, '--format', 'json', '--no-reports'], { cwd: ROOT, encoding: 'utf8' });
    expect(run.status).toBe(0);
    const summary = JSON.parse(run.stdout);
    expect(summary.parameters.storeys).toBe(20);
    expect(summary.grossFloorArea).toBe(30 * 30 * 20);
    // The note about settings the CLI does not apply goes to stderr, so the JSON on stdout stays clean
    expect(run.stderr).toMatch(/not applied here: carbonBudget/);
  }, CLI_TIMEOUT_MS);
});
