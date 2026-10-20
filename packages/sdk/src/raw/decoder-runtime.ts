export type WireField = {
  readonly name: string;
  readonly required: boolean;
  readonly missingValue?: unknown;
  readonly skipNull?: boolean;
  readonly schema: WireSchema;
};

export type WireVariantShape =
  | { readonly kind: "unit" }
  | { readonly kind: "newtype"; readonly value: WireSchema }
  | { readonly kind: "tuple"; readonly items: readonly WireSchema[] }
  | { readonly kind: "object"; readonly fields: readonly WireField[]; readonly denyUnknownFields: boolean };

export type WireSchema =
  | { readonly kind: "null" }
  | { readonly kind: "boolean" }
  | { readonly kind: "string" }
  | { readonly kind: "integer"; readonly minimum: number; readonly maximum: number }
  | { readonly kind: "reference"; readonly name: string }
  | { readonly kind: "nullable"; readonly value: WireSchema }
  | { readonly kind: "array"; readonly items: WireSchema; readonly maximumItems?: number; readonly exactItems?: number }
  | { readonly kind: "tuple"; readonly items: readonly WireSchema[] }
  | { readonly kind: "object"; readonly fields: readonly WireField[]; readonly denyUnknownFields: boolean }
  | { readonly kind: "enum"; readonly variants: readonly { readonly name: string; readonly shape: WireVariantShape }[]; readonly denyUnknownFields: boolean }
  | { readonly kind: "digest" }
  | { readonly kind: "simInstant"; readonly fields: readonly WireField[] }
  | { readonly kind: "outcomeResult"; readonly success: WireSchema; readonly error: WireSchema; readonly lowercase: boolean };

type WireSchemaRegistry = Readonly<Record<string, WireSchema>>;

export function validateWire(
  registry: WireSchemaRegistry,
  schema: WireSchema,
  value: unknown,
  path: string,
): unknown {
  switch (schema.kind) {
    case "null":
      if (value !== null) return invalid(path, "expected null");
      return value;
    case "boolean":
      if (typeof value !== "boolean") return invalid(path, "expected a boolean");
      return value;
    case "string":
      if (typeof value !== "string") return invalid(path, "expected a string");
      return value;
    case "integer":
      if (typeof value !== "number" || !Number.isSafeInteger(value)) {
        return invalid(path, "expected an exact JSON integer");
      }
      if (value < schema.minimum || value > schema.maximum) {
        return invalid(path, `integer is outside ${schema.minimum}..=${schema.maximum}`);
      }
      return value;
    case "reference": {
      const referenced = registry[schema.name];
      if (referenced === undefined) return invalid(path, `missing wire schema ${schema.name}`);
      return validateWire(registry, referenced, value, path);
    }
    case "nullable":
      return value === null ? value : validateWire(registry, schema.value, value, path);
    case "array":
      return validateArray(registry, schema.items, value, path, schema.maximumItems, schema.exactItems);
    case "tuple":
      return validateTuple(registry, schema.items, value, path);
    case "object":
      return validateObject(registry, schema.fields, schema.denyUnknownFields, value, path);
    case "enum":
      return validateEnum(registry, schema, value, path);
    case "digest":
      if (typeof value !== "string" || !/^[0-9a-f]{64}$/.test(value)) {
        return invalid(path, "expected 64 lowercase hexadecimal characters");
      }
      return value;
    case "simInstant":
      return validateSimInstant(registry, schema.fields, value, path);
    case "outcomeResult":
      return validateEnum(registry, {
        kind: "enum",
        denyUnknownFields: true,
        variants: [
          { name: schema.lowercase ? "ok" : "Ok", shape: { kind: "newtype", value: schema.success } },
          { name: schema.lowercase ? "err" : "Err", shape: { kind: "newtype", value: schema.error } },
        ],
      }, value, path);
  }
}

export function normalizeWireForRust(
  registry: WireSchemaRegistry,
  schema: WireSchema,
  value: unknown,
): unknown {
  switch (schema.kind) {
    case "reference": {
      const referenced = registry[schema.name];
      if (referenced === undefined) throw new TypeError("missing wire schema " + schema.name);
      return normalizeWireForRust(registry, referenced, value);
    }
    case "nullable":
      return value === null ? null : normalizeWireForRust(registry, schema.value, value);
    case "array":
      return (value as ReadonlyArray<unknown>).map((item) => normalizeWireForRust(registry, schema.items, item));
    case "tuple":
      return schema.items.map((item, index) => normalizeWireForRust(registry, item, (value as ReadonlyArray<unknown>)[index]));
    case "object":
      return normalizeObjectForRust(registry, schema.fields, value as Record<string, unknown>);
    case "enum": {
      if (typeof value === "string") return value;
      const tagged = value as Record<string, unknown>;
      const name = Object.keys(tagged)[0]!;
      const variant = schema.variants.find((candidate) => candidate.name === name);
      if (variant === undefined) throw new TypeError("missing wire variant " + name);
      switch (variant.shape.kind) {
        case "unit": return value;
        case "newtype": return { [name]: normalizeWireForRust(registry, variant.shape.value, tagged[name]) };
        case "tuple":
          return { [name]: variant.shape.items.map((item, index) => normalizeWireForRust(registry, item, (tagged[name] as ReadonlyArray<unknown>)[index])) };
        case "object":
          return { [name]: normalizeObjectForRust(registry, variant.shape.fields, tagged[name] as Record<string, unknown>) };
      }
    }
    case "simInstant":
      return normalizeObjectForRust(registry, schema.fields, value as Record<string, unknown>);
    case "outcomeResult": {
      const tagged = value as Record<string, unknown>;
      const lowercase = schema.lowercase;
      const okName = lowercase ? "ok" : "Ok";
      const errName = lowercase ? "err" : "Err";
      const name = Object.hasOwn(tagged, okName) ? okName : errName;
      const inner = name === okName ? schema.success : schema.error;
      return { [name]: normalizeWireForRust(registry, inner, tagged[name]) };
    }
    case "null":
    case "boolean":
    case "string":
    case "integer":
    case "digest":
      return value;
  }
}

export function rejectUnserializedWireFields(source: unknown, serialized: unknown, path: string): void {
  if (Array.isArray(source) && Array.isArray(serialized)) {
    for (let index = 0; index < source.length; index += 1) {
      rejectUnserializedWireFields(source[index], serialized[index], path + "[" + index + "]");
    }
    return;
  }
  if (!isWireObject(source) || !isWireObject(serialized)) return;
  for (const name of Object.keys(source)) {
    if (!Object.hasOwn(serialized, name)) invalid(path + "[" + JSON.stringify(name) + "]", "field is discarded by Rust serialization");
    rejectUnserializedWireFields(source[name], serialized[name], path + "[" + JSON.stringify(name) + "]");
  }
}

function normalizeObjectForRust(
  registry: WireSchemaRegistry,
  fields: readonly WireField[],
  value: Record<string, unknown>,
): Record<string, unknown> {
  const normalized: Record<string, unknown> = {};
  for (const field of fields) {
    if (Object.hasOwn(value, field.name)) {
      if (field.skipNull === true && value[field.name] === null) continue;
      normalized[field.name] = normalizeWireForRust(registry, field.schema, value[field.name]);
    } else if (Object.hasOwn(field, "missingValue")) {
      normalized[field.name] = normalizeWireForRust(registry, field.schema, field.missingValue);
    }
  }
  return normalized;
}

function validateArray(
  registry: WireSchemaRegistry,
  item: WireSchema,
  value: unknown,
  path: string,
  maximumItems?: number,
  exactItems?: number,
): unknown {
  if (!Array.isArray(value)) return invalid(path, "expected an array");
  if (maximumItems !== undefined && value.length > maximumItems) {
    return invalid(path, `array has more than ${maximumItems} items`);
  }
  if (exactItems !== undefined && value.length !== exactItems) {
    return invalid(path, `array must have exactly ${exactItems} items`);
  }
  for (let index = 0; index < value.length; index += 1) {
    validateWire(registry, item, value[index], `${path}[${index}]`);
  }
  return value;
}

function validateTuple(
  registry: WireSchemaRegistry,
  items: readonly WireSchema[],
  value: unknown,
  path: string,
): unknown {
  if (!Array.isArray(value) || value.length !== items.length) {
    return invalid(path, `expected a tuple with ${items.length} items`);
  }
  for (let index = 0; index < items.length; index += 1) {
    validateWire(registry, items[index], value[index], `${path}[${index}]`);
  }
  return value;
}

function validateObject(
  registry: WireSchemaRegistry,
  fields: readonly WireField[],
  denyUnknownFields: boolean,
  value: unknown,
  path: string,
): unknown {
  if (!isWireObject(value)) return invalid(path, "expected an object");
  const fieldsByName = new Map(fields.map((field) => [field.name, field]));
  for (const field of fields) {
    const fieldPath = `${path}[${JSON.stringify(field.name)}]`;
    if (!Object.hasOwn(value, field.name)) {
      if (field.required) invalid(fieldPath, "required field is missing");
      continue;
    }
    validateWire(registry, field.schema, value[field.name], fieldPath);
  }
  if (denyUnknownFields) {
    for (const name of Object.keys(value)) {
      if (!fieldsByName.has(name)) invalid(`${path}[${JSON.stringify(name)}]`, "unknown field");
    }
  }
  return value;
}

function validateEnum(
  registry: WireSchemaRegistry,
  schema: Extract<WireSchema, { readonly kind: "enum" }>,
  value: unknown,
  path: string,
): unknown {
  const byName = new Map(schema.variants.map((variant) => [variant.name, variant]));
  if (typeof value === "string") {
    const variant = byName.get(value);
    if (variant?.shape.kind !== "unit") return invalid(path, "expected a known unit variant");
    return value;
  }
  if (!isWireObject(value)) return invalid(path, "expected an externally tagged enum");
  const tags = Object.keys(value);
  if (tags.length !== 1) return invalid(path, "externally tagged enum must have exactly one tag");
  const name = tags[0];
  const variant = byName.get(name);
  if (variant === undefined || variant.shape.kind === "unit") {
    return invalid(path, `unknown or invalid enum variant ${JSON.stringify(name)}`);
  }
  validateVariantShape(registry, variant.shape, value[name], `${path}[${JSON.stringify(name)}]`);
  return value;
}

function validateVariantShape(
  registry: WireSchemaRegistry,
  shape: WireVariantShape,
  value: unknown,
  path: string,
): unknown {
  switch (shape.kind) {
    case "unit":
      return invalid(path, "unit variants use their string tag");
    case "newtype":
      return validateWire(registry, shape.value, value, path);
    case "tuple":
      return validateTuple(registry, shape.items, value, path);
    case "object":
      return validateObject(registry, shape.fields, shape.denyUnknownFields, value, path);
  }
}

function validateSimInstant(
  registry: WireSchemaRegistry,
  fields: readonly WireField[],
  value: unknown,
  path: string,
): unknown {
  validateObject(registry, fields, false, value, path);
  if (!isWireObject(value)) return value;
  const fraction = value.subminute_millis;
  if (typeof fraction !== "number" || fraction >= 60_000) {
    return invalid(`${path}["subminute_millis"]`, "subminute milliseconds must be below 60000");
  }
  return value;
}

function isWireObject(value: unknown): value is Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const prototype = Object.getPrototypeOf(value);
  return prototype === Object.prototype || prototype === null;
}

function invalid(path: string, message: string): never {
  throw new TypeError(`${path}: ${message}`);
}
