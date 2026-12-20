/**
 * Base for parametric civil assets. Holds validated parameters, derived quantities and a
 * recalculation cascade. Domains subclass it and implement `calculateDerived()`.
 *
 * Concept-level only: derived values are pre-design estimates, not construction quantities.
 */
export class AssetModel {
  /**
   * @param {object} params   raw parameters
   * @param {object} schema   { key: { min, max, default, type: 'number'|'enum', values? } }
   * @param {object} context  fixed inputs for calculateDerived (e.g. standards); set before first calculation
   */
  constructor(params, schema, context = {}) {
    this._schema = schema;
    this.context = context;
    this.parameters = AssetModel.validate(params || {}, schema);
    this.derived = {};
    this._recalculate();
  }

  static validate(params, schema) {
    const out = {};
    for (const [key, rule] of Object.entries(schema)) {
      const raw = params[key] ?? rule.default;
      if (rule.type === 'enum') {
        if (!rule.values.includes(raw)) {
          throw new RangeError(`${key} must be one of ${rule.values.join(', ')}; got ${raw}`);
        }
        out[key] = raw;
      } else {
        const n = Number(raw);
        if (!Number.isFinite(n)) throw new TypeError(`${key} must be a number; got ${raw}`);
        out[key] = Math.min(rule.max, Math.max(rule.min, n));
      }
    }
    return out;
  }

  /** Update parameters (validated and clamped) and recalculate everything. */
  update(changes) {
    this.parameters = AssetModel.validate({ ...this.parameters, ...changes }, this._schema);
    this._recalculate();
    return this;
  }

  _recalculate() {
    this.derived = this.calculateDerived(this.parameters) || {};
  }

  /** Override in subclasses. Must be pure: returns derived quantities from parameters. */
  calculateDerived() {
    throw new Error('calculateDerived() must be implemented by the subclass');
  }
}

export default AssetModel;
