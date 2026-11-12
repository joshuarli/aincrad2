use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};
use syn::parse::Parse;
use syn::punctuated::Punctuated;
use syn::{Attribute, Expr, Fields, Ident, Item, LitStr, Token, Type, UseTree, Visibility, braced, parenthesized};

type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Default, PartialEq, Eq)]
struct SerdeAttrs {
    rename: Option<String>,
    rename_all: Option<String>,
    transparent: bool,
    deny_unknown_fields: bool,
    default: bool,
    default_with: Option<String>,
    with: Option<String>,
    skip_serializing_if: bool,
}

#[derive(Clone, Default)]
struct MacroPolicy {
    serialize: bool,
    deserialize: bool,
    deny_unknown_fields: bool,
    transparent: bool,
    rename_all: Option<String>,
}

#[derive(Clone)]
struct WireField {
    name: Option<String>,
    ty: Type,
    attrs: SerdeAttrs,
}

#[derive(Clone)]
struct WireVariant {
    name: String,
    fields: Vec<WireField>,
    style: Style,
    attrs: SerdeAttrs,
    is_default: bool,
}

#[derive(Clone, Copy)]
enum Style {
    Unit,
    Newtype,
    Tuple,
    Named,
}

#[derive(Clone)]
enum DefinitionKind {
    Struct { fields: Vec<WireField>, style: Style },
    Enum { variants: Vec<WireVariant> },
}

#[derive(Clone)]
struct Definition {
    name: String,
    attrs: SerdeAttrs,
    kind: DefinitionKind,
    source: String,
}

struct WireModel {
    selected: BTreeMap<String, Definition>,
    constants: BTreeMap<String, Expr>,
    default_values: BTreeMap<(String, String), String>,
}

struct GeneratedArtifacts {
    typescript: String,
    enum_cases: String,
    rust_oracle: String,
}

#[derive(Clone)]
enum Schema {
    Null,
    Boolean,
    String,
    Integer { min: i64, max: u64 },
    SignedInteger { min: i64, max: i64 },
    Reference(String),
    Nullable(Box<Schema>),
    Array { item: Box<Schema>, max: Option<usize>, exact: Option<usize> },
    Tuple(Vec<Schema>),
    Object { fields: Vec<SchemaField>, deny_unknown_fields: bool },
    Enum { variants: Vec<(String, SchemaVariant)>, deny_unknown_fields: bool },
    Digest,
    Permille,
    BoundedSigned,
    SimInstant { fields: Vec<SchemaField> },
    OutcomeResult { success: Box<Schema>, error: Box<Schema>, lowercase: bool },
}

#[derive(Clone)]
enum SchemaVariant {
    Unit,
    Newtype(Box<Schema>),
    Tuple(Vec<Schema>),
    Object { fields: Vec<SchemaField>, deny_unknown_fields: bool },
}

#[derive(Clone)]
struct SchemaField {
    name: String,
    required: bool,
    omitted_value: Option<String>,
    skip_null: bool,
    schema: Schema,
}

struct IdInput {
    name: Ident,
    repr: Type,
}

impl Parse for IdInput {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let _attrs = input.call(Attribute::parse_outer)?;
        let name = input.parse()?;
        let contents;
        parenthesized!(contents in input);
        let repr = contents.parse()?;
        Ok(Self { name, repr })
    }
}

struct MintedIdInput {
    name: Ident,
}

impl Parse for MintedIdInput {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let _attrs = input.call(Attribute::parse_outer)?;
        let name = input.parse()?;
        input.parse::<Token![,]>()?;
        let _: Ident = input.parse()?;
        if !input.is_empty() { input.parse::<Token![,]>()?; }
        Ok(Self { name })
    }
}

struct ChoiceInput {
    name: Ident,
    variants: Vec<Ident>,
}

impl Parse for ChoiceInput {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        let contents;
        braced!(contents in input);
        let variants = Punctuated::<Ident, Token![,]>::parse_terminated(&contents)?
            .into_iter()
            .collect();
        Ok(Self { name, variants })
    }
}

struct ListedInput {
    name: Ident,
    variants: Vec<(Ident, String)>,
}

impl Parse for ListedInput {
    fn parse(input: syn::parse::ParseStream<'_>) -> syn::Result<Self> {
        let _attrs = input.call(Attribute::parse_outer)?;
        let name = input.parse()?;
        let contents;
        braced!(contents in input);
        let mut variants = Vec::new();
        while !contents.is_empty() {
            let variant = contents.parse()?;
            contents.parse::<Token![=>]>()?;
            let wire_name: LitStr = contents.parse()?;
            variants.push((variant, wire_name.value()));
            if contents.is_empty() {
                break;
            }
            contents.parse::<Token![,]>()?;
        }
        Ok(Self { name, variants })
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("protocol export failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mode = env::args().nth(1).unwrap_or_else(|| "--write".into());
    if mode != "--write" && mode != "--check" {
        return Err(format!("expected --write or --check, found {mode}"));
    }
    if env::args().nth(2).is_some() {
        return Err("unexpected extra argument".into());
    }
    let root = workspace_root_from(env::var_os("A2_PROTOCOL_EXPORT_ROOT"))?;
    let mut artifacts = generate(&root)?;
    let enum_fixture = root.join("tests/conformance/sdk-enum-variants.json");
    let existing_enum_fixture = fs::read_to_string(&enum_fixture).ok();
    artifacts.enum_cases = merge_enum_serializations(
        &artifacts.enum_cases,
        existing_enum_fixture.as_deref(),
        mode == "--check",
    )?;
    for (relative, rendered) in [
        ("packages/sdk/src/raw/generated.ts", artifacts.typescript),
        ("tests/conformance/sdk-enum-variants.json", artifacts.enum_cases),
        ("tools/protocol-export/tests/enum-oracle-generated.rs", artifacts.rust_oracle),
    ] {
        let output = root.join(relative);
        if mode == "--check" {
            let existing = fs::read_to_string(&output).map_err(|error| format!("{}: {error}", output.display()))?;
            if existing != rendered {
                return Err(format!("{} is stale; run with --write", output.display()));
            }
        } else {
            fs::create_dir_all(output.parent().ok_or("generated output has no parent directory")?)
                .map_err(|error| format!("{}: {error}", output.display()))?;
            fs::write(&output, rendered).map_err(|error| format!("{}: {error}", output.display()))?;
        }
    }
    Ok(())
}

fn workspace_root_from(value: Option<std::ffi::OsString>) -> Result<PathBuf> {
    let value = value.ok_or("A2_PROTOCOL_EXPORT_ROOT is required")?;
    let root = PathBuf::from(value).canonicalize().map_err(|error| error.to_string())?;
    if !root.is_dir() {
        return Err(format!("protocol export root is not a directory: {}", root.display()));
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::workspace_root_from;

    #[test]
    fn workspace_root_fails_when_invocation_root_is_missing() {
        assert_eq!(workspace_root_from(None).unwrap_err(), "A2_PROTOCOL_EXPORT_ROOT is required");
    }

    #[test]
    fn wire_model_includes_minted_item_ids() {
        let root=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap();
        let model=super::load_wire_model(root).unwrap();
        let id=model.selected.get("ItemId").unwrap();
        let super::DefinitionKind::Struct {fields,..}=&id.kind else {panic!("item id must be a struct")};
        assert_eq!(fields.len(),1);
        assert!(matches!(&fields[0].ty,syn::Type::Path(path) if path.path.is_ident("u32")));
        assert!(id.attrs.transparent);
    }
}

fn merge_enum_serializations(generated: &str, existing: Option<&str>, require_all: bool) -> Result<String> {
    let mut generated: serde_json::Value = serde_json::from_str(generated).map_err(|error| error.to_string())?;
    let existing: Option<serde_json::Value> = existing
        .map(serde_json::from_str)
        .transpose()
        .map_err(|error| format!("existing enum fixture is invalid JSON: {error}"))?;
    let mut serialized_by_variant = BTreeMap::new();
    if let Some(existing) = existing {
        for definition in existing["enums"].as_array().ok_or("existing enum fixture has no enums array")? {
            let name = definition["name"].as_str().ok_or("existing enum fixture has an unnamed enum")?;
            for variant in definition["variants"].as_array().ok_or("existing enum fixture has a variantless enum")? {
                let tag = variant["tag"].as_str().ok_or("existing enum fixture has an untagged variant")?;
                if let Some(serialized) = variant.get("serialized") {
                    serialized_by_variant.insert((name.to_owned(), tag.to_owned()), serialized.clone());
                }
            }
        }
    }
    let mut missing = Vec::new();
    for definition in generated["enums"].as_array_mut().ok_or("generated enum fixture has no enums array")? {
        let name = definition["name"].as_str().ok_or("generated enum fixture has an unnamed enum")?.to_owned();
        for variant in definition["variants"].as_array_mut().ok_or("generated enum fixture has a variantless enum")? {
            let tag = variant["tag"].as_str().ok_or("generated enum fixture has an untagged variant")?.to_owned();
            if let Some(serialized) = serialized_by_variant.get(&(name.clone(), tag.clone())) {
                variant["serialized"] = serialized.clone();
            } else {
                missing.push(format!("{name}::{tag}"));
            }
        }
    }
    if require_all && !missing.is_empty() {
        return Err(format!(
            "Rust-serialized enum witnesses are missing for {}; run the Rust refresh test after --write",
            missing.join(", ")
        ));
    }
    serde_json::to_string_pretty(&generated)
        .map(|value| value + "\n")
        .map_err(|error| error.to_string())
}

fn generate(root: &Path) -> Result<GeneratedArtifacts> {
    let model = load_wire_model(root)?;
    Ok(GeneratedArtifacts {
        typescript: generate_typescript(&model)?,
        enum_cases: generate_enum_cases(&model)?,
        rust_oracle: generate_rust_oracle(&model)?,
    })
}

fn load_wire_model(root: &Path) -> Result<WireModel> {
    let mut definitions = BTreeMap::new();
    let mut constants = BTreeMap::new();
    let mut default_values = BTreeMap::new();
    let runtime_aliases = public_use_aliases(&root.join("crates/runtime/src/lib.rs"))?;
    let mut sources = Vec::new();
    collect_rust_files(&root.join("crates/protocol/src"), &mut sources)?;
    collect_rust_files(&root.join("crates/server/src"), &mut sources)?;
    sources.push(root.join("crates/runtime/src/lib.rs"));
    if root.join("crates/gateway/src").is_dir() {
        collect_rust_files(&root.join("crates/gateway/src"), &mut sources)?;
    }
    for relative in [
        "crates/base/src/ids.rs",
        "crates/base/src/scene.rs",
        "crates/base/src/lists.rs",
        "crates/base/src/condition.rs",
        "crates/base/src/identity.rs",
        "crates/base/src/fixed.rs",
        "crates/base/src/time.rs",
        "crates/release/src/schema.rs",
    ] {
        sources.push(root.join(relative));
    }
    sources.sort();
    sources.dedup();
    for path in &sources {
        parse_source(root, path, &mut definitions, &mut constants, &mut default_values, &runtime_aliases)?;
    }
    if !definitions.contains_key("Observation") || !definitions.contains_key("Turn") {
        return Err("the protocol roots Observation and Turn were not found".into());
    }
    let selected = select_definitions(&definitions, &constants)?;
    Ok(WireModel { selected, constants, default_values })
}

fn generate_typescript(model: &WireModel) -> Result<String> {
    let selected = &model.selected;
    let constants = &model.constants;
    let default_values = &model.default_values;
    let command_definitions = definition_closure(&selected, &["Command"], &constants)?;
    let mut rendered = String::new();
    rendered.push_str("import { normalizeWireForRust, rejectUnserializedWireFields, validateWire, type WireSchema } from \"./decoder-runtime\";\n\n");
    rendered.push_str("declare const wireBrand: unique symbol;\n\n");
    for definition in selected.values() {
        render_type(&mut rendered, definition, &selected, &constants)?;
    }
    rendered.push_str("export const wireLimits = {\n");
    for name in ["PROTOCOL_VERSION", "MAX_ACTS_PER_TURN", "MAX_COMMAND_BYTES", "MAX_PENDING", "MAX_BATCH", "MAX_EVENT_PAGE", "MAX_OUTBOX_PENDING", "MAX_WORK", "MAX_DATABASE_WAIT_MILLIS", "MAX_DATABASE_SILENCE_MILLIS", "MAX_BRIDGE_QUEUE", "MAX_BRIDGE_RESPONSE_BYTES", "MAX_BRIDGE_FRAME_BYTES", "MAX_BRIDGE_REQUESTS", "BRIDGE_DEADLINE_MILLIS"] {
        if let Some(expression) = constants.get(name) {
            let value = eval_integer(expression, &constants)?;
            rendered.push_str(&format!("  {name}: {value},\n"));
        }
    }
    rendered.push_str("} as const;\n\n");
    rendered.push_str("export const wireSchemas = {\n");
    for definition in selected.values() {
        let schema = schema_for_definition_with_defaults(definition, &selected, &constants, command_definitions.contains(&definition.name), &default_values)?;
        rendered.push_str(&format!("  {}: {},\n", definition.name, schema_to_ts(&schema)));
    }
    rendered.push_str("} satisfies Readonly<Record<string, WireSchema>>;\n\n");
    for definition in selected.values() {
        if definition.name == "Command" {
            rendered.push_str("export function validateCommandWire(value: unknown): Command {\n  const validated = validateWire(wireSchemas, wireSchemas.Command, value, \"Command\");\n  const serialized = normalizeWireForRust(wireSchemas, wireSchemas.Command, validated);\n  rejectUnserializedWireFields(validated, serialized, \"Command\");\n  return validated as Command;\n}\n\n");
            rendered.push_str("export function normalizeCommandForRust(value: unknown): Command {\n  const validated = validateCommandWire(value);\n  return normalizeWireForRust(wireSchemas, wireSchemas.Command, validated) as Command;\n}\n\n");
        } else {
            rendered.push_str(&format!(
                "export function validate{}Wire(value: unknown): {} {{\n  return validateWire(wireSchemas, wireSchemas.{}, value, \"{}\") as {};\n}}\n\n",
                definition.name, definition.name, definition.name, definition.name, definition.name
            ));
        }
    }
    Ok(rendered)
}

fn generate_enum_cases(model: &WireModel) -> Result<String> {
    let mut enums = Vec::new();
    for definition in model.selected.values() {
        let DefinitionKind::Enum { .. } = &definition.kind else { continue; };
        let schema = schema_for_definition(definition, &model.selected, &model.constants)?;
        let Schema::Enum { variants, .. } = schema else { return Err(format!("{} did not export an enum schema", definition.name)); };
        let mut cases = Vec::new();
        for (tag, variant) in variants {
            let wire = json_for_variant(
                &tag,
                &variant,
                &model.selected,
                &model.constants,
                &mut BTreeSet::new(),
            )?;
            cases.push(json!({ "tag": tag, "wire": wire }));
        }
        enums.push(json!({ "name": definition.name, "variants": cases }));
    }
    serde_json::to_string_pretty(&json!({ "enums": enums }))
        .map(|value| value + "\n")
        .map_err(|error| error.to_string())
}

fn generate_rust_oracle(model: &WireModel) -> Result<String> {
    let mut rendered = String::from("pub fn serialize_enum_case(name: &str, wire: serde_json::Value) -> Result<serde_json::Value, String> {\n    match name {\n");
    for definition in model.selected.values() {
        if !matches!(definition.kind, DefinitionKind::Enum { .. }) { continue; }
        if definition.name == "GatewayResult" {
            rendered.push_str("        \"GatewayResult\" => serialize_gateway_result(wire),\n");
            continue;
        }
        let path = rust_type_path(definition)?;
        rendered.push_str(&format!(
            "        {:?} => {{\n            let decoded = serde_json::from_value::<{}>(wire).map_err(|error| error.to_string())?;\n            serde_json::to_value(decoded).map_err(|error| error.to_string())\n        }},\n",
            definition.name, path
        ));
    }
    rendered.push_str("        _ => Err(format!(\"no Rust serde oracle for {name}\")),\n    }\n}\n\n");
    rendered.push_str(
        "fn serialize_gateway_result(wire: serde_json::Value) -> Result<serde_json::Value, String> {\n    let variants = wire.as_object().ok_or(\"gateway result is not an object\")?;\n    if variants.len() != 1 { return Err(\"gateway result must have one variant\".into()); }\n    let (tag, payload) = variants.iter().next().ok_or(\"gateway result is empty\")?;\n    let result = match tag.as_str() {\n        \"ok\" => {\n            let payload = serde_json::from_value::<a2_server::bridge::BridgePayload>(payload.clone()).map_err(|error| error.to_string())?;\n            a2_gateway::GatewayResult::Ok(payload)\n        }\n        \"err\" => {\n            let category = serde_json::from_value::<a2_server::bridge::BridgeErrorCategory>(payload.get(\"category\").cloned().ok_or(\"gateway error has no category\")?).map_err(|error| error.to_string())?;\n            let message = payload.get(\"message\").and_then(serde_json::Value::as_str).ok_or(\"gateway error has no string message\")?;\n            if message != \"\" { return Err(\"generated gateway error witness did not use the static empty message\".into()); }\n            a2_gateway::GatewayResult::Err(a2_gateway::GatewayFailure { category, message: \"\" })\n        }\n        _ => return Err(format!(\"unknown gateway result variant {tag}\")),\n    };\n    let encoded = serde_json::to_value(result).map_err(|error| error.to_string())?;\n    if encoded == wire { Ok(encoded) } else { Err(format!(\"Rust serde changed the GatewayResult witness: {encoded}\")) }\n}\n",
    );
    Ok(rendered)
}

fn rust_type_path(definition: &Definition) -> Result<String> {
    let source = definition.source.as_str();
    if source.starts_with("crates/gateway/src/") {
        return Ok(format!("a2_gateway::{}", definition.name));
    }
    let (crate_name, rust_crate) = if source.starts_with("crates/base/src/") {
        ("base", "a2_base")
    } else if source.starts_with("crates/protocol/src/") {
        ("protocol", "a2_protocol")
    } else if source.starts_with("crates/runtime/src/") {
        ("runtime", "a2_runtime")
    } else if source.starts_with("crates/server/src/") {
        ("server", "a2_server")
    } else if source.starts_with("crates/release/src/") {
        ("release", "a2_release")
    } else {
        return Err(format!("no Rust serde crate mapping for {} from {source}", definition.name));
    };
    let module = source.strip_prefix(&format!("crates/{crate_name}/src/")).ok_or("Rust source path lost its crate root")?;
    let module = module.strip_suffix(".rs").ok_or("Rust source file has no .rs suffix")?;
    if module == "lib" {
        return Ok(format!("{rust_crate}::{}", definition.name));
    }
    if module.ends_with("/mod") {
        let module = module.strip_suffix("/mod").unwrap();
        return Ok(format!("{rust_crate}::{}::{}", module.replace('/', "::"), definition.name));
    }
    if crate_name == "release" {
        return Ok(format!("a2_release::{}", definition.name));
    }
    Ok(format!("{rust_crate}::{}::{}", module.replace('/', "::"), definition.name))
}

fn json_for_variant(
    tag: &str,
    variant: &SchemaVariant,
    definitions: &BTreeMap<String, Definition>,
    constants: &BTreeMap<String, Expr>,
    active: &mut BTreeSet<String>,
) -> Result<Value> {
    match variant {
        SchemaVariant::Unit => Ok(json!(tag)),
        SchemaVariant::Newtype(value) => {
            let mut output = Map::new();
            output.insert(tag.to_owned(), json_for_schema(value, definitions, constants, active)?);
            Ok(Value::Object(output))
        }
        SchemaVariant::Tuple(values) => {
            let values = values.iter().map(|value| json_for_schema(value, definitions, constants, active)).collect::<Result<Vec<_>>>()?;
            let mut output = Map::new();
            output.insert(tag.to_owned(), Value::Array(values));
            Ok(Value::Object(output))
        }
        SchemaVariant::Object { fields, .. } => {
            let mut output = Map::new();
            output.insert(tag.to_owned(), json_for_object(fields, definitions, constants, active)?);
            Ok(Value::Object(output))
        }
    }
}

fn json_for_schema(
    schema: &Schema,
    definitions: &BTreeMap<String, Definition>,
    constants: &BTreeMap<String, Expr>,
    active: &mut BTreeSet<String>,
) -> Result<Value> {
    match schema {
        Schema::Null => Ok(Value::Null),
        Schema::Boolean => Ok(json!(false)),
        Schema::String => Ok(json!("")),
        Schema::Integer { min, .. } | Schema::SignedInteger { min, .. } => Ok(json!(min)),
        Schema::Reference(name) => {
            if !active.insert(name.clone()) { return Err(format!("recursive minimum wire value for {name}")); }
            let definition = definitions.get(name).ok_or_else(|| format!("missing definition for {name}"))?;
            let schema = schema_for_definition(definition, definitions, constants)?;
            let value = json_for_schema(&schema, definitions, constants, active);
            active.remove(name);
            value
        }
        Schema::Nullable(_) => Ok(Value::Null),
        Schema::Array { item, exact, .. } => {
            let count = exact.unwrap_or(0);
            (0..count).map(|_| json_for_schema(item, definitions, constants, active)).collect::<Result<Vec<_>>>().map(Value::Array)
        }
        Schema::Tuple(items) => items.iter().map(|item| json_for_schema(item, definitions, constants, active)).collect::<Result<Vec<_>>>().map(Value::Array),
        Schema::Object { fields, .. } => json_for_object(fields, definitions, constants, active),
        Schema::Enum { variants, .. } => {
            let mut failure = None;
            for (tag, variant) in variants {
                match json_for_variant(tag, variant, definitions, constants, active) {
                    Ok(value) => return Ok(value),
                    Err(error) => failure = Some(error),
                }
            }
            Err(failure.unwrap_or_else(|| "enum has no variants".into()))
        }
        Schema::Digest => Ok(json!("0".repeat(64))),
        Schema::Permille | Schema::BoundedSigned => Ok(json!(0)),
        Schema::SimInstant { fields } => json_for_object(fields, definitions, constants, active),
        Schema::OutcomeResult { success, lowercase, .. } => {
            let tag = if *lowercase { "ok" } else { "Ok" };
            let mut output = Map::new();
            output.insert(tag.to_owned(), json_for_schema(success, definitions, constants, active)?);
            Ok(Value::Object(output))
        }
    }
}

fn json_for_object(
    fields: &[SchemaField],
    definitions: &BTreeMap<String, Definition>,
    constants: &BTreeMap<String, Expr>,
    active: &mut BTreeSet<String>,
) -> Result<Value> {
    let mut output = Map::new();
    for field in fields.iter().filter(|field| field.required) {
        output.insert(field.name.clone(), json_for_schema(&field.schema, definitions, constants, active)?);
    }
    Ok(Value::Object(output))
}

fn collect_rust_files(directory: &Path, output: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries = fs::read_dir(directory)
        .map_err(|error| format!("{}: {error}", directory.display()))?
        .map(|entry| entry.map(|entry| entry.path()).map_err(|error| error.to_string()))
        .collect::<Result<Vec<_>>>()?;
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect_rust_files(&path, output)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            output.push(path);
        }
    }
    Ok(())
}

fn public_use_aliases(path: &Path) -> Result<BTreeMap<String, String>> {
    let source = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let file = syn::parse_file(&source).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut aliases = BTreeMap::new();
    for item in file.items {
        let Item::Use(item) = item else { continue; };
        if !matches!(item.vis, Visibility::Public(_)) { continue; }
        let mut imports = Vec::new();
        flatten_use_tree(&item.tree, "", &mut imports);
        for (path, local) in imports {
            if !path.starts_with("a2_protocol::") { continue; }
            let exported = path.rsplit("::").next().ok_or("empty public protocol re-export")?;
            insert_alias(&mut aliases, local, exported.to_owned(), "runtime re-export")?;
        }
    }
    Ok(aliases)
}

fn runtime_import_aliases(items: &[Item], runtime_aliases: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>> {
    let mut aliases = BTreeMap::new();
    for item in items {
        let Item::Use(item) = item else { continue; };
        let mut imports = Vec::new();
        flatten_use_tree(&item.tree, "", &mut imports);
        for (path, local) in imports {
            if !path.starts_with("a2_runtime::") { continue; }
            let imported = path.rsplit("::").next().ok_or("empty runtime import")?;
            let canonical = runtime_aliases.get(imported).cloned().unwrap_or_else(|| imported.to_owned());
            insert_alias(&mut aliases, local, canonical, "runtime import")?;
        }
    }
    Ok(aliases)
}

fn flatten_use_tree(tree: &UseTree, prefix: &str, imports: &mut Vec<(String, String)>) {
    match tree {
        UseTree::Path(path) => {
            let next = if prefix.is_empty() { path.ident.to_string() } else { format!("{prefix}::{}", path.ident) };
            flatten_use_tree(&path.tree, &next, imports);
        }
        UseTree::Name(name) => {
            let ident = name.ident.to_string();
            let path = if prefix.is_empty() { ident.clone() } else { format!("{prefix}::{ident}") };
            imports.push((path, ident));
        }
        UseTree::Rename(rename) => {
            let ident = rename.ident.to_string();
            let path = if prefix.is_empty() { ident } else { format!("{prefix}::{ident}") };
            imports.push((path, rename.rename.to_string()));
        }
        UseTree::Group(group) => group.items.iter().for_each(|item| flatten_use_tree(item, prefix, imports)),
        UseTree::Glob(_) => {}
    }
}

fn insert_alias(aliases: &mut BTreeMap<String, String>, name: String, canonical: String, source: &str) -> Result<()> {
    if let Some(previous) = aliases.insert(name.clone(), canonical.clone()) {
        if previous != canonical {
            return Err(format!("ambiguous {source} for {name}: {previous} and {canonical}"));
        }
    }
    Ok(())
}

fn resolve_type_aliases(ty: &mut Type, aliases: &BTreeMap<String, String>) {
    match ty {
        Type::Path(path) => {
            for segment in &mut path.path.segments {
                if let Some(canonical) = aliases.get(&segment.ident.to_string()) {
                    segment.ident = Ident::new(canonical, segment.ident.span());
                }
                if let syn::PathArguments::AngleBracketed(arguments) = &mut segment.arguments {
                    for argument in &mut arguments.args {
                        if let syn::GenericArgument::Type(inner) = argument {
                            resolve_type_aliases(inner, aliases);
                        }
                    }
                }
            }
        }
        Type::Array(array) => resolve_type_aliases(&mut array.elem, aliases),
        Type::Tuple(tuple) => tuple.elems.iter_mut().for_each(|inner| resolve_type_aliases(inner, aliases)),
        Type::Group(group) => resolve_type_aliases(&mut group.elem, aliases),
        Type::Paren(paren) => resolve_type_aliases(&mut paren.elem, aliases),
        Type::Reference(reference) => resolve_type_aliases(&mut reference.elem, aliases),
        _ => {}
    }
}

fn select_definitions(all: &BTreeMap<String, Definition>, constants: &BTreeMap<String, Expr>) -> Result<BTreeMap<String, Definition>> {
    let mut selected = BTreeSet::new();
    let protocol_roots = ["Observation", "Turn", "NormalizedInput", "SessionInput", "LifecyclePage"];
    let runtime_roots = ["AdvanceResult"];
    let server_roots = [
        "Command", "Intent", "ReceiptState", "Receipt", "Event", "PublicationPayload",
        "BridgeRequest", "BridgeOperation", "EventCursor", "BridgeResponse", "BridgePayload",
        "BridgeIdentity", "BridgeErrorCategory", "BridgeError",
    ];
    let gateway_roots = ["GatewayCommand", "GatewayEnvelope", "GatewayResult", "GatewayFailure"];
    for definition in all.values() {
        let protocol = definition.source.starts_with("crates/protocol/src/") && protocol_roots.contains(&definition.name.as_str());
        let server = definition.source.starts_with("crates/server/src/") && !definition.source.contains("/pg/") && !definition.source.ends_with("/pg.rs") && server_roots.contains(&definition.name.as_str());
        let runtime = definition.source == "crates/runtime/src/lib.rs" && runtime_roots.contains(&definition.name.as_str());
        let gateway = definition.source.starts_with("crates/gateway/src/") && gateway_roots.contains(&definition.name.as_str());
        if protocol || server || runtime || gateway || definition.name == "Signed" {
            selected.insert(definition.name.clone());
        }
    }
    let mut pending = selected.iter().cloned().collect::<Vec<_>>();
    while let Some(name) = pending.pop() {
        let definition = all.get(&name).ok_or_else(|| format!("missing definition for {name}"))?;
        let schema = schema_for_definition(definition, all, constants)?;
        let mut refs = BTreeSet::new();
        schema_references(&schema, &mut refs);
        type_references(definition, &mut refs);
        refs.retain(|reference| all.contains_key(reference));
        for reference in refs {
            if selected.insert(reference.clone()) {
                pending.push(reference);
            }
        }
    }
    Ok(selected.into_iter().map(|name| (name.clone(), all[&name].clone())).collect())
}

fn definition_closure(
    definitions: &BTreeMap<String, Definition>,
    roots: &[&str],
    constants: &BTreeMap<String, Expr>,
) -> Result<BTreeSet<String>> {
    let mut selected = BTreeSet::new();
    let mut pending = roots.iter().map(|root| (*root).to_owned()).collect::<Vec<_>>();
    while let Some(name) = pending.pop() {
        if !selected.insert(name.clone()) {
            continue;
        }
        let definition = definitions.get(&name).ok_or_else(|| format!("missing wire definition for {name}"))?;
        let schema = schema_for_definition(definition, definitions, constants)?;
        let mut references = BTreeSet::new();
        schema_references(&schema, &mut references);
        type_references(definition, &mut references);
        references.retain(|reference| definitions.contains_key(reference));
        pending.extend(references);
    }
    Ok(selected)
}

fn type_references(definition: &Definition, output: &mut BTreeSet<String>) {
    match &definition.kind {
        DefinitionKind::Struct { fields, .. } => fields.iter().for_each(|field| type_references_from_type(&field.ty, output)),
        DefinitionKind::Enum { variants } => variants.iter().for_each(|variant| variant.fields.iter().for_each(|field| type_references_from_type(&field.ty, output))),
    }
}

fn type_references_from_type(ty: &Type, output: &mut BTreeSet<String>) {
    match ty {
        Type::Path(path) => {
            if let Some(segment) = path.path.segments.last() {
                if matches!(segment.ident.to_string().as_str(), "Option" | "Vec" | "Arc" | "FixedVec" | "Result") {
                    if let syn::PathArguments::AngleBracketed(args) = &segment.arguments {
                        for argument in &args.args {
                            if let syn::GenericArgument::Type(ty) = argument { type_references_from_type(ty, output); }
                        }
                    }
                } else {
                    output.insert(segment.ident.to_string());
                }
            }
        }
        Type::Array(array) => type_references_from_type(&array.elem, output),
        Type::Slice(slice) => type_references_from_type(&slice.elem, output),
        Type::Tuple(tuple) => tuple.elems.iter().for_each(|ty| type_references_from_type(ty, output)),
        Type::Group(group) => type_references_from_type(&group.elem, output),
        Type::Reference(reference) => type_references_from_type(&reference.elem, output),
        _ => {}
    }
}

fn parse_source(
    root: &Path,
    path: &Path,
    definitions: &mut BTreeMap<String, Definition>,
    constants: &mut BTreeMap<String, Expr>,
    default_values: &mut BTreeMap<(String, String), String>,
    runtime_aliases: &BTreeMap<String, String>,
) -> Result<()> {
    let source = fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let file = syn::parse_file(&source).map_err(|error| format!("{}: {error}", path.display()))?;
    let relative = path.strip_prefix(root).map_err(|error| error.to_string())?.display().to_string();
    for item in &file.items {
        if let Item::Fn(function) = item {
            if let Some(value) = constant_function_value(&function.block) {
                default_values.insert((relative.clone(), function.sig.ident.to_string()), value);
            }
        }
    }
    let type_aliases = runtime_import_aliases(&file.items, runtime_aliases)?;
    let mut macro_policies = BTreeMap::new();
    for item in &file.items {
        if let Item::Macro(item) = item {
            if item.mac.path.is_ident("macro_rules") {
                if let Some(name) = &item.ident {
                    if matches!(name.to_string().as_str(), "contract" | "define_id" | "define_minted_id" | "choices" | "listed") {
                        macro_policies.insert(name.to_string(), parse_macro_policy(name, &item.mac.tokens.to_string())?);
                    }
                }
            }
        }
    }
    for item in file.items {
        if !source_item_is_selected(&relative, &item) {
            continue;
        }
        parse_item(&relative, item, &macro_policies, &type_aliases, definitions, constants)?;
    }
    Ok(())
}

fn constant_function_value(block: &syn::Block) -> Option<String> {
    let syn::Stmt::Expr(expression, None) = block.stmts.last()? else { return None; };
    match expression {
        Expr::Lit(literal) => match &literal.lit {
            syn::Lit::Bool(value) => Some(value.value.to_string()),
            syn::Lit::Int(value) => value.base10_parse::<i128>().ok().map(|number| number.to_string()),
            syn::Lit::Str(value) => Some(ts_string(&value.value())),
            _ => None,
        },
        _ => None,
    }
}

fn source_item_is_selected(source: &str, item: &Item) -> bool {
    if let Item::Macro(item)=item {
        let name=item.mac.path.segments.last().map(|segment|segment.ident.to_string()).unwrap_or_default();
        if source=="crates/base/src/ids.rs" && matches!(name.as_str(),"holds_no_ids"|"tuple_holds_ids")
            || source=="crates/protocol/src/minted_ids.rs" && name=="holds_ids" {return false;}
    }
    if source == "crates/server/src/pg.rs" || source.starts_with("crates/server/src/pg/") {
        return false;
    }
    if source == "crates/base/src/fixed.rs" {
        return matches!(item, Item::Struct(item) if item.ident == "Permille" || item.ident == "Signed");
    }
    if source == "crates/release/src/schema.rs" {
        return matches!(item, Item::Struct(item) if item.ident == "Digest");
    }
    true
}

fn parse_macro_policy(name: &Ident, body: &str) -> Result<MacroPolicy> {
    let policy = match name.to_string().as_str() {
        "contract" => MacroPolicy {
            serialize: body.contains("Serialize"),
            deserialize: body.contains("Deserialize"),
            deny_unknown_fields: body.contains("deny_unknown_fields"),
            ..MacroPolicy::default()
        },
        "define_id" | "define_minted_id" => MacroPolicy {
            serialize: body.contains("Serialize"),
            deserialize: body.contains("Deserialize"),
            transparent: body.contains("serde (transparent)"),
            ..MacroPolicy::default()
        },
        "listed" | "choices" => MacroPolicy {
            serialize: body.contains("Serialize"),
            deserialize: body.contains("Deserialize"),
            rename_all: Some("kebab-case".into()),
            ..MacroPolicy::default()
        },
        other => return Err(format!("unrecognized source macro {other}")),
    };
    if !policy.serialize || !policy.deserialize {
        return Err(format!("wire macro {name} must derive both Serialize and Deserialize"));
    }
    if (name == "define_id" || name == "define_minted_id") && !policy.transparent {
        return Err("define_id must keep its transparent serde representation".into());
    }
    if name == "define_minted_id" && (!body.contains("pub u32") || !body.contains("serialize_u32")) {
        return Err("define_minted_id must keep its u32 wire representation".into());
    }
    Ok(policy)
}

fn parse_item(
    source: &str,
    item: Item,
    macros: &BTreeMap<String, MacroPolicy>,
    type_aliases: &BTreeMap<String, String>,
    definitions: &mut BTreeMap<String, Definition>,
    constants: &mut BTreeMap<String, Expr>,
) -> Result<()> {
    match item {
        Item::Struct(item) if matches!(item.vis, Visibility::Public(_)) => {
            let derives = derive_flags(&item.attrs)?;
            if !derives.0 && !derives.1 && item.ident != "Digest" {
                return Ok(());
            }
            let attrs = parse_serde_attrs(&item.attrs)?;
            if item.fields.is_empty() && attrs.transparent {
                return Err(format!("transparent unit struct {} is unsupported in {source}", item.ident));
            }
            let (fields, style) = parse_fields(&item.fields, type_aliases)?;
            insert_definition(definitions, Definition {
                name: item.ident.to_string(), attrs, kind: DefinitionKind::Struct { fields, style }, source: source.into(),
            })
        }
        Item::Enum(item) if matches!(item.vis, Visibility::Public(_)) => {
            let derives = derive_flags(&item.attrs)?;
            if !derives.0 && !derives.1 {
                return Ok(());
            }
            let attrs = parse_serde_attrs(&item.attrs)?;
            let variants = item.variants.iter().map(|variant| parse_variant(variant, type_aliases)).collect::<Result<Vec<_>>>()?;
            insert_definition(definitions, Definition { name: item.ident.to_string(), attrs, kind: DefinitionKind::Enum { variants }, source: source.into() })
        }
        Item::Const(item) if matches!(item.vis, Visibility::Public(_)) => {
            constants.insert(item.ident.to_string(), *item.expr);
            Ok(())
        }
        Item::Macro(item) => {
            if item.mac.path.is_ident("macro_rules") || item.mac.path.is_ident("thread_local") {
                return Ok(());
            }
            let macro_name = item.mac.path.segments.last().map(|segment| segment.ident.to_string()).unwrap_or_default();
            match macro_name.as_str() {
                "contract" => {
                    let policy = macros.get("contract").ok_or_else(|| format!("contract invocation without a source definition in {source}"))?;
                    let expanded = syn::parse2::<syn::File>(item.mac.tokens).map_err(|error| format!("contract! in {source}: {error}"))?;
                    for item in expanded.items {
                        parse_contract_item(source, item, policy, type_aliases, definitions, constants)?;
                    }
                    Ok(())
                }
                "define_id" => {
                    let policy = macros.get("define_id").ok_or_else(|| format!("define_id invocation without a source definition in {source}"))?;
                    let input = syn::parse2::<IdInput>(item.mac.tokens).map_err(|error| format!("define_id! in {source}: {error}"))?;
                    let attrs = SerdeAttrs { transparent: policy.transparent, ..SerdeAttrs::default() };
                    let mut repr = input.repr;
                    resolve_type_aliases(&mut repr, type_aliases);
                    insert_definition(definitions, Definition {
                        name: input.name.to_string(), attrs,
                        kind: DefinitionKind::Struct { fields: vec![WireField { name: None, ty: repr, attrs: SerdeAttrs::default() }], style: Style::Newtype },
                        source: source.into(),
                    })
                }
                "define_minted_id" => {
                    let policy = macros.get("define_minted_id").ok_or_else(|| format!("define_minted_id invocation without a source definition in {source}"))?;
                    let input = syn::parse2::<MintedIdInput>(item.mac.tokens).map_err(|error| format!("define_minted_id! in {source}: {error}"))?;
                    let attrs = SerdeAttrs { transparent: policy.transparent, ..SerdeAttrs::default() };
                    insert_definition(definitions, Definition {
                        name: input.name.to_string(), attrs,
                        kind: DefinitionKind::Struct { fields: vec![WireField { name: None, ty: syn::parse_quote!(u32), attrs: SerdeAttrs::default() }], style: Style::Newtype },
                        source: source.into(),
                    })
                }
                "choices" => {
                    let policy = macros.get("choices").ok_or_else(|| format!("choices invocation without a source definition in {source}"))?;
                    let input = syn::parse2::<ChoiceInput>(item.mac.tokens).map_err(|error| format!("choices! in {source}: {error}"))?;
                    insert_unit_enum(definitions, source, input.name, input.variants, policy.rename_all.clone())
                }
                "listed" => {
                    let policy = macros.get("listed").ok_or_else(|| format!("listed invocation without a source definition in {source}"))?;
                    let input = syn::parse2::<ListedInput>(item.mac.tokens).map_err(|error| format!("listed! in {source}: {error}"))?;
                    let mut variants = Vec::new();
                    for (variant, wire_name) in input.variants {
                        let expected = rename(&variant.to_string(), policy.rename_all.as_deref()).unwrap();
                        if wire_name != expected {
                            return Err(format!("listed! wire spelling {wire_name} for {} differs from serde spelling {expected}", variant));
                        }
                        variants.push(variant);
                    }
                    insert_unit_enum(definitions, source, input.name, variants, policy.rename_all.clone())
                }
                other => Err(format!("unsupported top-level macro invocation {other}! in {source}")),
            }
        }
        _ => Ok(()),
    }
}

fn parse_contract_item(
    source: &str,
    item: Item,
    policy: &MacroPolicy,
    type_aliases: &BTreeMap<String, String>,
    definitions: &mut BTreeMap<String, Definition>,
    constants: &mut BTreeMap<String, Expr>,
) -> Result<()> {
    let mut definitions_with_policy = BTreeMap::new();
    match item {
        Item::Struct(item) if matches!(item.vis, Visibility::Public(_)) => {
            let mut attrs = parse_serde_attrs(&item.attrs)?;
            attrs.deny_unknown_fields |= policy.deny_unknown_fields;
            let (fields, style) = parse_fields(&item.fields, type_aliases)?;
            definitions_with_policy.insert(item.ident.to_string(), Definition { name: item.ident.to_string(), attrs, kind: DefinitionKind::Struct { fields, style }, source: source.into() });
        }
        Item::Enum(item) if matches!(item.vis, Visibility::Public(_)) => {
            let mut attrs = parse_serde_attrs(&item.attrs)?;
            attrs.deny_unknown_fields |= policy.deny_unknown_fields;
            let variants = item.variants.iter().map(|variant| parse_variant(variant, type_aliases)).collect::<Result<Vec<_>>>()?;
            definitions_with_policy.insert(item.ident.to_string(), Definition { name: item.ident.to_string(), attrs, kind: DefinitionKind::Enum { variants }, source: source.into() });
        }
        Item::Const(item) if matches!(item.vis, Visibility::Public(_)) => {
            constants.insert(item.ident.to_string(), *item.expr);
        }
        _ => {}
    }
    if definitions_with_policy.is_empty() {
        return Ok(());
    }
    for (_, definition) in definitions_with_policy {
        insert_definition(definitions, definition)?;
    }
    Ok(())
}

fn insert_unit_enum(
    definitions: &mut BTreeMap<String, Definition>,
    source: &str,
    name: Ident,
    variants: Vec<Ident>,
    rename_all: Option<String>,
) -> Result<()> {
    let variants = variants.into_iter().map(|variant| WireVariant {
        name: variant.to_string(), fields: Vec::new(), style: Style::Unit, attrs: SerdeAttrs::default(), is_default: false,
    }).collect();
    insert_definition(definitions, Definition {
        name: name.to_string(), attrs: SerdeAttrs { rename_all, ..SerdeAttrs::default() },
        kind: DefinitionKind::Enum { variants }, source: source.into(),
    })
}

fn insert_definition(definitions: &mut BTreeMap<String, Definition>, definition: Definition) -> Result<()> {
    if let Some(previous) = definitions.get(&definition.name) {
        return Err(format!("duplicate wire type {} in {} and {}", definition.name, previous.source, definition.source));
    }
    definitions.insert(definition.name.clone(), definition);
    Ok(())
}

fn parse_variant(variant: &syn::Variant, type_aliases: &BTreeMap<String, String>) -> Result<WireVariant> {
    let (fields, style) = parse_fields(&variant.fields, type_aliases)?;
    let attrs = parse_serde_attrs(&variant.attrs)?;
    if attrs.transparent || attrs.default || attrs.with.is_some() {
        return Err(format!("unsupported serde attributes on variant {}", variant.ident));
    }
    if attrs.rename_all.is_some() && !matches!(style, Style::Named) {
        return Err(format!("rename_all requires named variant fields on {}", variant.ident));
    }
    let is_default = variant.attrs.iter().any(|attribute| attribute.path().is_ident("default"));
    Ok(WireVariant { name: variant.ident.to_string(), fields, style, attrs, is_default })
}

fn parse_fields(fields: &Fields, type_aliases: &BTreeMap<String, String>) -> Result<(Vec<WireField>, Style)> {
    match fields {
        Fields::Unit => Ok((Vec::new(), Style::Unit)),
        Fields::Named(fields) => Ok((fields.named.iter().map(|field| {
            let mut ty = field.ty.clone();
            resolve_type_aliases(&mut ty, type_aliases);
            Ok(WireField { name: field.ident.as_ref().map(ToString::to_string), ty, attrs: parse_serde_attrs(&field.attrs)? })
        }).collect::<Result<Vec<_>>>()?, Style::Named)),
        Fields::Unnamed(fields) => {
            let style = if fields.unnamed.len() == 1 { Style::Newtype } else { Style::Tuple };
            Ok((fields.unnamed.iter().map(|field| {
                let mut ty = field.ty.clone();
                resolve_type_aliases(&mut ty, type_aliases);
                Ok(WireField { name: None, ty, attrs: parse_serde_attrs(&field.attrs)? })
            }).collect::<Result<Vec<_>>>()?, style))
        }
    }
}

fn derive_flags(attrs: &[Attribute]) -> Result<(bool, bool)> {
    let mut serial = false;
    let mut deserial = false;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("derive")) {
        let paths = attr.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
            .map_err(|error| format!("derive: {error}"))?;
        for path in paths {
            if path.is_ident("Serialize") || path.segments.last().is_some_and(|part| part.ident == "Serialize") { serial = true; }
            if path.is_ident("Deserialize") || path.segments.last().is_some_and(|part| part.ident == "Deserialize") { deserial = true; }
        }
    }
    Ok((serial, deserial))
}

fn parse_serde_attrs(attrs: &[Attribute]) -> Result<SerdeAttrs> {
    let mut result = SerdeAttrs::default();
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                result.rename = Some(meta.value()?.parse::<LitStr>()?.value());
                Ok(())
            } else if meta.path.is_ident("rename_all") {
                result.rename_all = Some(meta.value()?.parse::<LitStr>()?.value());
                Ok(())
            } else if meta.path.is_ident("deny_unknown_fields") {
                result.deny_unknown_fields = true;
                Ok(())
            } else if meta.path.is_ident("transparent") {
                result.transparent = true;
                Ok(())
            } else if meta.path.is_ident("default") {
                result.default = true;
                if meta.input.peek(Token![=]) {
                    result.default_with = Some(meta.value()?.parse::<LitStr>()?.value());
                }
                Ok(())
            } else if meta.path.is_ident("with") {
                result.with = Some(meta.value()?.parse::<LitStr>()?.value());
                Ok(())
            } else if meta.path.is_ident("skip_serializing_if") {
                let predicate = meta.value()?.parse::<LitStr>()?.value();
                if predicate != "Option::is_none" && predicate != "std::option::Option::is_none" {
                    return Err(meta.error(format!("unsupported skip_serializing_if predicate {predicate}")));
                }
                result.skip_serializing_if = true;
                Ok(())
            } else {
                Err(meta.error("unsupported serde attribute in protocol exporter"))
            }
        }).map_err(|error| format!("serde attribute: {error}"))?;
    }
    if let Some(rename_all) = &result.rename_all {
        if rename_all != "kebab-case" && rename_all != "lowercase" {
            return Err(format!("unsupported serde rename_all value {rename_all}"));
        }
    }
    Ok(result)
}

fn schema_for_definition(definition: &Definition, definitions: &BTreeMap<String, Definition>, constants: &BTreeMap<String, Expr>) -> Result<Schema> {
    schema_for_definition_with_defaults(definition, definitions, constants, false, &BTreeMap::new())
}

fn schema_for_definition_with_defaults(
    definition: &Definition,
    definitions: &BTreeMap<String, Definition>,
    constants: &BTreeMap<String, Expr>,
    normalize_defaults: bool,
    default_values: &BTreeMap<(String, String), String>,
) -> Result<Schema> {
    match definition.name.as_str() {
        "Permille" => return Ok(Schema::Permille),
        "Signed" => return Ok(Schema::BoundedSigned),
        "SimInstant" => {
            let DefinitionKind::Struct { fields, .. } = &definition.kind else { return Err("SimInstant must remain a struct wire type".into()); };
            let names = fields.iter().filter_map(|field| field.name.as_deref()).collect::<Vec<_>>();
            if names != ["minute", "subminute_millis"] {
                return Err("SimInstant custom decoder expects minute and subminute_millis fields".into());
            }
            if definition.attrs.transparent || definition.attrs.deny_unknown_fields || definition.attrs.default || fields.iter().any(|field| field.attrs != SerdeAttrs::default()) {
                return Err("SimInstant custom decoder attributes changed".into());
            }
            return Ok(Schema::SimInstant { fields: fields.iter().map(|field| {
                let name = field.name.clone().ok_or("SimInstant has an unnamed field")?;
                Ok(SchemaField {
                    name,
                    required: true,
                    omitted_value: None,
                    skip_null: false,
                    schema: schema_for_type(&field.ty, &field.attrs, definitions, constants)?,
                })
            }).collect::<Result<Vec<_>>>()? });
        }
        "Digest" => return Ok(Schema::Digest),
        _ => {}
    }
    match &definition.kind {
        DefinitionKind::Struct { fields, style } => {
            if matches!(style, Style::Unit) {
                return Ok(Schema::Null);
            }
            if definition.attrs.transparent {
                if fields.len() != 1 { return Err(format!("transparent type {} must have one field", definition.name)); }
                return schema_for_type(&fields[0].ty, &fields[0].attrs, definitions, constants);
            }
            if matches!(style, Style::Newtype) {
                return schema_for_type(&fields[0].ty, &fields[0].attrs, definitions, constants);
            }
            if matches!(style, Style::Tuple) {
                return Ok(Schema::Tuple(fields.iter().map(|field| schema_for_type(&field.ty, &field.attrs, definitions, constants)).collect::<Result<Vec<_>>>()?));
            }
            let mut output = Vec::new();
            for field in fields {
                let wire_name = wire_field_name(field, definition.attrs.rename_all.as_deref())?;
                output.push(SchemaField {
                    name: wire_name,
                    required: field_required(field, &definition.attrs),
                    omitted_value: if normalize_defaults {
                        field_omitted_value(field, &definition.attrs, &definition.source, definitions, default_values)?
                    } else {
                        None
                    },
                    skip_null: normalize_defaults && field.attrs.skip_serializing_if && is_option(&field.ty),
                    schema: schema_for_field(field, definitions, constants)?,
                });
            }
            Ok(Schema::Object { fields: output, deny_unknown_fields: definition.attrs.deny_unknown_fields })
        }
        DefinitionKind::Enum { variants } => {
            if definition.attrs.transparent || definition.attrs.default {
                return Err(format!("unsupported container serde attributes on enum {}", definition.name));
            }
            let mut output = Vec::new();
            for variant in variants {
                let name = variant.attrs.rename.clone().unwrap_or_else(|| rename(&variant.name, definition.attrs.rename_all.as_deref()).unwrap_or_else(|| variant.name.clone()));
                let payload = match variant.style {
                    Style::Unit => SchemaVariant::Unit,
                    Style::Newtype => SchemaVariant::Newtype(Box::new(schema_for_type(&variant.fields[0].ty, &variant.fields[0].attrs, definitions, constants)?)),
                    Style::Tuple => SchemaVariant::Tuple(variant.fields.iter().map(|field| schema_for_type(&field.ty, &field.attrs, definitions, constants)).collect::<Result<Vec<_>>>()?),
                    Style::Named => {
                        let fields = variant.fields.iter().map(|field| {
                            let wire_name = wire_field_name(field, variant.attrs.rename_all.as_deref())?;
                            Ok(SchemaField {
                                name: wire_name,
                                required: field_required(field, &SerdeAttrs::default()),
                                omitted_value: if normalize_defaults {
                                    field_omitted_value(field, &SerdeAttrs::default(), &definition.source, definitions, default_values)?
                                } else {
                                    None
                                },
                                skip_null: normalize_defaults && field.attrs.skip_serializing_if && is_option(&field.ty),
                                schema: schema_for_field(field, definitions, constants)?,
                            })
                        }).collect::<Result<Vec<_>>>()?;
                        SchemaVariant::Object { fields, deny_unknown_fields: definition.attrs.deny_unknown_fields || variant.attrs.deny_unknown_fields }
                    }
                };
                output.push((name, payload));
            }
            Ok(Schema::Enum { variants: output, deny_unknown_fields: definition.attrs.deny_unknown_fields })
        }
    }
}

fn custom_field_schema(field: &WireField, definitions: &BTreeMap<String, Definition>, constants: &BTreeMap<String, Expr>) -> Result<Schema> {
    match field.attrs.with.as_deref() {
        Some("outcome_result") => {
            let (success, error) = result_arguments(&field.ty)?;
            Ok(Schema::OutcomeResult {
                success: Box::new(schema_for_type(success, &SerdeAttrs::default(), definitions, constants)?),
                error: Box::new(schema_for_type(error, &SerdeAttrs::default(), definitions, constants)?),
                lowercase: true,
            })
        }
        Some(codec) => Err(format!("unsupported custom serde codec {codec}")),
        None => schema_for_type(&field.ty, &field.attrs, definitions, constants),
    }
}

fn schema_for_field(field: &WireField, definitions: &BTreeMap<String, Definition>, constants: &BTreeMap<String, Expr>) -> Result<Schema> {
    if field.attrs.skip_serializing_if && field.attrs.with.is_none() && is_option(&field.ty) {
        return schema_for_type(&field.ty, &SerdeAttrs::default(), definitions, constants);
    }
    custom_field_schema(field, definitions, constants)
}

fn result_arguments(ty: &Type) -> Result<(&Type, &Type)> {
    let Type::Path(path) = ty else { return Err("outcome_result field must use std::result::Result".into()); };
    let segment = path.path.segments.last().ok_or("empty Result path")?;
    if segment.ident != "Result" { return Err("outcome_result field must use Result".into()); }
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else { return Err("Result must have type arguments".into()); };
    if args.args.len() != 2 { return Err("Result must have exactly two type arguments".into()); }
    let mut types = args.args.iter().filter_map(|arg| if let syn::GenericArgument::Type(ty) = arg { Some(ty) } else { None });
    let success = types.next().ok_or("Result success type is missing")?;
    let error = types.next().ok_or("Result error type is missing")?;
    if types.next().is_some() { return Err("Result has unexpected generic arguments".into()); }
    Ok((success, error))
}

fn schema_for_type(ty: &Type, field_attrs: &SerdeAttrs, definitions: &BTreeMap<String, Definition>, constants: &BTreeMap<String, Expr>) -> Result<Schema> {
    if field_attrs.with.is_some() {
        return Err("custom serde field must be handled by its codec".into());
    }
    match ty {
        Type::Path(path) => {
            let segment = path.path.segments.last().ok_or("empty type path")?;
            let name = segment.ident.to_string();
            match name.as_str() {
                "bool" => Ok(Schema::Boolean),
                "String" | "str" => Ok(Schema::String),
                "u8" => Ok(Schema::Integer { min: 0, max: u8::MAX.into() }),
                "u16" => Ok(Schema::Integer { min: 0, max: u16::MAX.into() }),
                "u32" => Ok(Schema::Integer { min: 0, max: u32::MAX.into() }),
                "i8" => Ok(Schema::SignedInteger { min: i8::MIN.into(), max: i8::MAX.into() }),
                "i16" => Ok(Schema::SignedInteger { min: i16::MIN.into(), max: i16::MAX.into() }),
                "i32" => Ok(Schema::SignedInteger { min: i32::MIN.into(), max: i32::MAX.into() }),
                "Option" => {
                    let inner = one_type_argument(segment)?;
                    Ok(Schema::Nullable(Box::new(schema_for_type(inner, &SerdeAttrs::default(), definitions, constants)?)))
                }
                "Vec" | "Arc" => {
                    let inner = one_type_argument(segment)?;
                    Ok(Schema::Array { item: Box::new(schema_for_type(inner, &SerdeAttrs::default(), definitions, constants)?), max: None, exact: None })
                }
                "FixedVec" => {
                    let args = type_arguments(segment)?;
                    if args.len() != 2 { return Err("FixedVec requires element type and capacity".into()); }
                    let item = match args.first().unwrap() { syn::GenericArgument::Type(ty) => schema_for_type(ty, &SerdeAttrs::default(), definitions, constants)?, _ => return Err("FixedVec element is not a type".into()) };
                    let capacity = match args.get(1).unwrap() { syn::GenericArgument::Const(expr) => eval_usize(expr, constants)?, _ => return Err("FixedVec capacity is not a const expression".into()) };
                    Ok(Schema::Array { item: Box::new(item), max: Some(capacity), exact: None })
                }
                "Result" => {
                    let (success, error) = result_arguments(ty)?;
                    Ok(Schema::OutcomeResult {
                        success: Box::new(schema_for_type(success, &SerdeAttrs::default(), definitions, constants)?),
                        error: Box::new(schema_for_type(error, &SerdeAttrs::default(), definitions, constants)?),
                        lowercase: false,
                    })
                }
                "u64" | "i64" | "usize" | "isize" | "f32" | "f64" => Err(format!("unsupported protocol scalar {name}")),
                _ => {
                    if !definitions.contains_key(&name) { return Err(format!("unresolved wire type {name}")); }
                    Ok(Schema::Reference(name))
                }
            }
        }
        Type::Reference(reference) => schema_for_type(&reference.elem, field_attrs, definitions, constants),
        Type::Array(array) => {
            let exact = eval_usize(&array.len, constants)?;
            Ok(Schema::Array { item: Box::new(schema_for_type(&array.elem, &SerdeAttrs::default(), definitions, constants)?), max: Some(exact), exact: Some(exact) })
        }
        Type::Slice(slice) => Ok(Schema::Array { item: Box::new(schema_for_type(&slice.elem, &SerdeAttrs::default(), definitions, constants)?), max: None, exact: None }),
        Type::Tuple(tuple) => Ok(Schema::Tuple(tuple.elems.iter().map(|ty| schema_for_type(ty, &SerdeAttrs::default(), definitions, constants)).collect::<Result<Vec<_>>>()?)),
        Type::Group(group) => schema_for_type(&group.elem, field_attrs, definitions, constants),
        other => Err(format!("unsupported Rust wire type {}", other.to_token_stream_string())),
    }
}

fn one_type_argument(segment: &syn::PathSegment) -> Result<&Type> {
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else { return Err(format!("{} requires type arguments", segment.ident)); };
    if args.args.len() != 1 { return Err(format!("{} requires one type argument", segment.ident)); }
    match args.args.first().unwrap() {
        syn::GenericArgument::Type(ty) => Ok(ty),
        _ => Err(format!("{} argument is not a type", segment.ident)),
    }
}

fn type_arguments(segment: &syn::PathSegment) -> Result<Vec<syn::GenericArgument>> {
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else { return Err(format!("{} requires type arguments", segment.ident)); };
    Ok(args.args.iter().cloned().collect())
}

trait ToTokenString {
    fn to_token_stream_string(&self) -> String;
}

impl ToTokenString for Type {
    fn to_token_stream_string(&self) -> String { quote_type(self) }
}

fn quote_type(ty: &Type) -> String {
    match ty {
        Type::Path(path) => path.path.segments.iter().map(|segment| segment.ident.to_string()).collect::<Vec<_>>().join("::"),
        Type::Array(array) => format!("[{}; ...]", quote_type(&array.elem)),
        Type::Tuple(tuple) => format!("({})", tuple.elems.iter().map(quote_type).collect::<Vec<_>>().join(",")),
        Type::Reference(reference) => format!("&{}", quote_type(&reference.elem)),
        _ => "unsupported type syntax".into(),
    }
}

fn is_option(ty: &Type) -> bool {
    matches!(ty, Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "Option"))
}

fn field_required(field: &WireField, attrs: &SerdeAttrs) -> bool {
    !attrs.default && !field.attrs.default && !field.attrs.skip_serializing_if && !is_option(&field.ty)
}

fn field_omitted_value(
    field: &WireField,
    container_attrs: &SerdeAttrs,
    source: &str,
    definitions: &BTreeMap<String, Definition>,
    default_values: &BTreeMap<(String, String), String>,
) -> Result<Option<String>> {
    if container_attrs.default_with.is_some() {
        return Err(format!("container default function on a command wire type is unsupported in {source}"));
    }
    let explicit_default = field.attrs.default || container_attrs.default;
    let value = if let Some(function) = &field.attrs.default_with {
        let function = function.rsplit("::").next().unwrap_or(function);
        Some(default_values.get(&(source.to_owned(), function.to_owned()))
            .cloned()
            .ok_or_else(|| format!("default function {function} in {source} must return a supported literal"))?)
    } else if explicit_default {
        Some(default_for_type(&field.ty, definitions)?)
    } else if is_option(&field.ty) {
        Some("null".into())
    } else {
        None
    };
    if field.attrs.skip_serializing_if && value.as_deref() == Some("null") {
        Ok(None)
    } else {
        Ok(value)
    }
}

fn default_for_type(ty: &Type, definitions: &BTreeMap<String, Definition>) -> Result<String> {
    match ty {
        Type::Path(path) => {
            let segment = path.path.segments.last().ok_or("empty default type path")?;
            match segment.ident.to_string().as_str() {
                "bool" => Ok("false".into()),
                "u8" | "u16" | "u32" | "i8" | "i16" | "i32" => Ok("0".into()),
                "String" => Ok("\"\"".into()),
                "Option" => Ok("null".into()),
                "Vec" => Ok("[]".into()),
                name => {
                    let definition = definitions.get(name).ok_or_else(|| format!("unresolved default wire type {name}"))?;
                    match &definition.kind {
                        DefinitionKind::Enum { variants } => {
                            let defaults = variants.iter().filter(|variant| variant.is_default).collect::<Vec<_>>();
                            if defaults.len() != 1 || !matches!(defaults[0].style, Style::Unit) {
                                return Err(format!("default enum {name} must have exactly one unit #[default] variant"));
                            }
                            let variant = defaults[0];
                            let wire_name = variant.attrs.rename.clone()
                                .unwrap_or_else(|| rename(&variant.name, definition.attrs.rename_all.as_deref()).unwrap_or_else(|| variant.name.clone()));
                            Ok(ts_string(&wire_name))
                        }
                        _ => Err(format!("default for {name} cannot be derived from the Rust wire AST")),
                    }
                }
            }
        }
        _ => Err(format!("default for {} cannot be derived from the Rust wire AST", quote_type(ty))),
    }
}

fn wire_field_name(field: &WireField, rename_all: Option<&str>) -> Result<String> {
    let name = field.name.as_ref().ok_or("wire field is missing its Rust name")?;
    Ok(field.attrs.rename.clone().unwrap_or_else(|| rename(name, rename_all).unwrap_or_else(|| name.clone())))
}

fn eval_usize(expr: &Expr, constants: &BTreeMap<String, Expr>) -> Result<usize> {
    let value = eval_integer(expr, constants)?;
    usize::try_from(value).map_err(|_| "const expression is outside usize".into())
}

fn eval_integer(expr: &Expr, constants: &BTreeMap<String, Expr>) -> Result<i128> {
    match expr {
        Expr::Lit(literal) => match &literal.lit {
            syn::Lit::Int(value) => value.base10_parse::<i128>().map_err(|error| error.to_string()),
            _ => Err("const expression is not an integer".into()),
        },
        Expr::Path(path) => {
            let name = path.path.segments.last().ok_or("empty const path")?.ident.to_string();
            let value = constants.get(&name).ok_or_else(|| format!("unresolved integer constant {name}"))?;
            eval_integer(value, constants)
        }
        Expr::Binary(binary) => {
            let left = eval_integer(&binary.left, constants)?;
            let right = eval_integer(&binary.right, constants)?;
            match binary.op {
                syn::BinOp::Add(_) => left.checked_add(right),
                syn::BinOp::Sub(_) => left.checked_sub(right),
                syn::BinOp::Mul(_) => left.checked_mul(right),
                syn::BinOp::Div(_) => left.checked_div(right),
                _ => None,
            }.ok_or_else(|| "unsupported or overflowing const expression".into())
        }
        Expr::Group(group) => eval_integer(&group.expr, constants),
        Expr::Paren(paren) => eval_integer(&paren.expr, constants),
        _ => Err("unsupported const expression".into()),
    }
}

fn rename(value: &str, rule: Option<&str>) -> Option<String> {
    match rule {
        None => Some(value.into()),
        Some("kebab-case") => {
            let mut output = String::new();
            for (index, character) in value.chars().enumerate() {
                if character == '_' {
                    output.push('-');
                } else {
                    if character.is_ascii_uppercase() && index > 0 { output.push('-'); }
                    output.extend(character.to_lowercase());
                }
            }
            Some(output)
        }
        Some("lowercase") => Some(value.to_lowercase()),
        Some(_) => None,
    }
}

fn render_type(output: &mut String, definition: &Definition, definitions: &BTreeMap<String, Definition>, constants: &BTreeMap<String, Expr>) -> Result<()> {
    match &definition.kind {
        DefinitionKind::Struct { fields, style } => {
            if matches!(style, Style::Unit) {
                output.push_str(&format!("export type {} = null;\n\n", definition.name));
            } else if definition.attrs.transparent || matches!(style, Style::Newtype) {
                if definition.name == "Digest" {
                    output.push_str(&format!("export type {} = string & {{ readonly [wireBrand]: \"{}\" }};\n\n", definition.name, definition.name));
                } else if definition.name == "Permille" || definition.name == "Signed" || is_id_type(&definition.name) || definition.name == "AuthorityGeneration" || definition.name == "SimTime" {
                    output.push_str(&format!("export type {} = number & {{ readonly [wireBrand]: \"{}\" }};\n\n", definition.name, definition.name));
                } else {
                    if fields.len() != 1 { return Err(format!("unsupported transparent type {}", definition.name)); }
                    let inner = type_to_ts(&fields[0].ty, definitions, constants)?;
                    output.push_str(&format!("export type {} = {};\n\n", definition.name, inner));
                }
            } else if matches!(style, Style::Tuple) {
                let items = fields.iter().map(|field| type_to_ts(&field.ty, definitions, constants)).collect::<Result<Vec<_>>>()?;
                output.push_str(&format!("export type {} = readonly [{}];\n\n", definition.name, items.join(", ")));
            } else {
                output.push_str(&format!("export interface {} {{\n", definition.name));
                for field in fields {
                    let wire_name = wire_field_name(field, definition.attrs.rename_all.as_deref())?;
                    let optional = !field_required(field, &definition.attrs);
                    let value_type = field_type_to_ts(field, definitions, constants)?;
                    let suffix = if optional { "?" } else { "" };
                    output.push_str(&format!("  readonly {}{suffix}: {value_type};\n", ts_string(&wire_name)));
                }
                output.push_str("}\n\n");
            }
        }
        DefinitionKind::Enum { variants } => {
            let mut options = Vec::new();
            for variant in variants {
                let name = variant.attrs.rename.clone().unwrap_or_else(|| rename(&variant.name, definition.attrs.rename_all.as_deref()).unwrap_or_else(|| variant.name.clone()));
                match variant.style {
                    Style::Unit => options.push(ts_string(&name)),
                    Style::Newtype => options.push(format!("{{ readonly {}: {} }}", ts_string(&name), type_to_ts(&variant.fields[0].ty, definitions, constants)?)),
                    Style::Tuple => {
                        let items = variant.fields.iter().map(|field| type_to_ts(&field.ty, definitions, constants)).collect::<Result<Vec<_>>>()?;
                        options.push(format!("{{ readonly {}: readonly [{}] }}", ts_string(&name), items.join(", ")));
                    }
                    Style::Named => {
                        let fields = variant.fields.iter().map(|field| {
                            let wire_field = wire_field_name(field, variant.attrs.rename_all.as_deref())?;
                            let optional = !field_required(field, &SerdeAttrs::default());
                            let suffix = if optional { "?" } else { "" };
                            Ok(format!("readonly {}{suffix}: {}", ts_string(&wire_field), field_type_to_ts(field, definitions, constants)?))
                        }).collect::<Result<Vec<_>>>()?;
                        options.push(format!("{{ readonly {}: {{ {} }} }}", ts_string(&name), fields.join("; ")));
                    }
                }
            }
            output.push_str(&format!("export type {} = {};\n\n", definition.name, options.join(" | ")));
        }
    }
    Ok(())
}

fn type_to_ts(ty: &Type, definitions: &BTreeMap<String, Definition>, constants: &BTreeMap<String, Expr>) -> Result<String> {
    match ty {
        Type::Path(path) => {
            let segment = path.path.segments.last().ok_or("empty TypeScript type path")?;
            let name = segment.ident.to_string();
            match name.as_str() {
                "bool" => Ok("boolean".into()),
                "String" | "str" => Ok("string".into()),
                "u8" | "u16" | "u32" | "i8" | "i16" | "i32" => Ok("number".into()),
                "Option" => Ok(format!("{} | null", type_to_ts(one_type_argument(segment)?, definitions, constants)?)),
                "Vec" | "Arc" => Ok(format!("ReadonlyArray<{}>", type_to_ts(one_type_argument(segment)?, definitions, constants)?)),
                "FixedVec" => {
                    let args = type_arguments(segment)?;
                    if args.len() != 2 { return Err("FixedVec requires element type and capacity".into()); }
                    let inner = match &args[0] { syn::GenericArgument::Type(ty) => type_to_ts(ty, definitions, constants)?, _ => return Err("FixedVec element is not a type".into()) };
                    Ok(format!("ReadonlyArray<{inner}>"))
                }
                "Result" => {
                    let (success, error) = result_arguments(ty)?;
                    Ok(format!("{{ readonly Ok: {} }} | {{ readonly Err: {} }}", type_to_ts(success, definitions, constants)?, type_to_ts(error, definitions, constants)?))
                }
                "u64" | "i64" | "usize" | "isize" | "f32" | "f64" => Err(format!("unsupported TypeScript scalar {name}")),
                _ => {
                    if !definitions.contains_key(&name) { return Err(format!("unresolved TypeScript wire type {name}")); }
                    Ok(name)
                }
            }
        }
        Type::Reference(reference) => type_to_ts(&reference.elem, definitions, constants),
        Type::Array(array) => {
            let capacity = eval_usize(&array.len, constants)?;
            let inner = type_to_ts(&array.elem, definitions, constants)?;
            Ok(format!("readonly [{}]", vec![inner; capacity].join(", ")))
        }
        Type::Slice(slice) => Ok(format!("ReadonlyArray<{}>", type_to_ts(&slice.elem, definitions, constants)?)),
        Type::Tuple(tuple) => Ok(format!("readonly [{}]", tuple.elems.iter().map(|ty| type_to_ts(ty, definitions, constants)).collect::<Result<Vec<_>>>()?.join(", "))),
        Type::Group(group) => type_to_ts(&group.elem, definitions, constants),
        other => Err(format!("unsupported TypeScript wire type {}", other.to_token_stream_string())),
    }
}

fn is_id_type(name: &str) -> bool {
    name.ends_with("Id")
}

fn ts_string(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '\"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            character if character < ' ' => output.push_str(&format!("\\u{:04x}", u32::from(character))),
            character => output.push(character),
        }
    }
    output.push('\"');
    output
}

fn field_type_to_ts(field: &WireField, definitions: &BTreeMap<String, Definition>, constants: &BTreeMap<String, Expr>) -> Result<String> {
    if field.attrs.skip_serializing_if && field.attrs.with.is_none() && is_option(&field.ty) {
        type_to_ts(&field.ty, definitions, constants)
    } else if field.attrs.with.as_deref() == Some("outcome_result") {
        let (success, error) = result_arguments(&field.ty)?;
        Ok(format!("{{ readonly ok: {} }} | {{ readonly err: {} }}", type_to_ts(success, definitions, constants)?, type_to_ts(error, definitions, constants)?))
    } else {
        type_to_ts(&field.ty, definitions, constants)
    }
}

fn schema_to_ts(schema: &Schema) -> String {
    match schema {
        Schema::Boolean => "{ kind: \"boolean\" }".into(),
        Schema::Null => "{ kind: \"null\" }".into(),
        Schema::String => "{ kind: \"string\" }".into(),
        Schema::Integer { min, max } => format!("{{ kind: \"integer\", minimum: {min}, maximum: {max} }}"),
        Schema::SignedInteger { min, max } => format!("{{ kind: \"integer\", minimum: {min}, maximum: {max} }}"),
        Schema::Reference(name) => format!("{{ kind: \"reference\", name: \"{name}\" }}"),
        Schema::Nullable(inner) => format!("{{ kind: \"nullable\", value: {} }}", schema_to_ts(inner)),
        Schema::Array { item, max, exact } => {
            let mut fields = vec![format!("kind: \"array\""), format!("items: {}", schema_to_ts(item))];
            if let Some(max) = max { fields.push(format!("maximumItems: {max}")); }
            if let Some(exact) = exact { fields.push(format!("exactItems: {exact}")); }
            format!("{{ {} }}", fields.join(", "))
        }
        Schema::Tuple(items) => format!("{{ kind: \"tuple\", items: [{}] }}", items.iter().map(schema_to_ts).collect::<Vec<_>>().join(", ")),
        Schema::Object { fields, deny_unknown_fields } => {
            let fields = fields.iter().map(schema_field_to_ts).collect::<Vec<_>>();
            format!("{{ kind: \"object\", fields: [{}], denyUnknownFields: {deny_unknown_fields} }}", fields.join(", "))
        }
        Schema::Enum { variants, deny_unknown_fields } => {
            let variants = variants.iter().map(|(name, schema)| format!("{{ name: {}, shape: {} }}", ts_string(name), schema_variant_to_ts(schema))).collect::<Vec<_>>();
            format!("{{ kind: \"enum\", variants: [{}], denyUnknownFields: {deny_unknown_fields} }}", variants.join(", "))
        }
        Schema::Digest => "{ kind: \"digest\" }".into(),
        Schema::Permille => "{ kind: \"integer\", minimum: 0, maximum: 1000 }".into(),
        Schema::BoundedSigned => "{ kind: \"integer\", minimum: -1000, maximum: 1000 }".into(),
        Schema::SimInstant { fields } => {
            let fields = fields.iter().map(schema_field_to_ts).collect::<Vec<_>>();
            format!("{{ kind: \"simInstant\", fields: [{}] }}", fields.join(", "))
        }
        Schema::OutcomeResult { success, error, lowercase } => {
            let (ok, err) = if *lowercase { ("ok", "err") } else { ("Ok", "Err") };
            format!("{{ kind: \"enum\", variants: [{{ name: \"{ok}\", shape: {{ kind: \"newtype\", value: {} }} }}, {{ name: \"{err}\", shape: {{ kind: \"newtype\", value: {} }} }}], denyUnknownFields: true }}", schema_to_ts(success), schema_to_ts(error))
        }
    }
}

fn schema_field_to_ts(field: &SchemaField) -> String {
    let mut properties = vec![
        format!("name: {}", ts_string(&field.name)),
        format!("required: {}", field.required),
    ];
    if let Some(value) = &field.omitted_value {
        properties.push(format!("missingValue: {value}"));
    }
    if field.skip_null {
        properties.push("skipNull: true".into());
    }
    properties.push(format!("schema: {}", schema_to_ts(&field.schema)));
    format!("{{ {} }}", properties.join(", "))
}

fn schema_references(schema: &Schema, output: &mut BTreeSet<String>) {
    match schema {
        Schema::Reference(name) => { output.insert(name.clone()); }
        Schema::Nullable(inner) => schema_references(inner, output),
        Schema::Array { item, .. } => schema_references(item, output),
        Schema::Tuple(items) => items.iter().for_each(|item| schema_references(item, output)),
        Schema::Object { fields, .. } => fields.iter().for_each(|field| schema_references(&field.schema, output)),
        Schema::Enum { variants, .. } => variants.iter().for_each(|(_, variant)| match variant {
            SchemaVariant::Unit => {}
            SchemaVariant::Newtype(inner) => schema_references(inner, output),
            SchemaVariant::Tuple(items) => items.iter().for_each(|item| schema_references(item, output)),
            SchemaVariant::Object { fields, .. } => fields.iter().for_each(|field| schema_references(&field.schema, output)),
        }),
        Schema::OutcomeResult { success, error, .. } => {
            schema_references(success, output);
            schema_references(error, output);
        }
        Schema::SimInstant { fields } => fields.iter().for_each(|field| schema_references(&field.schema, output)),
        Schema::Null | Schema::Boolean | Schema::String | Schema::Integer { .. } | Schema::SignedInteger { .. } |
        Schema::Digest | Schema::Permille | Schema::BoundedSigned => {}
    }
}

fn schema_variant_to_ts(schema: &SchemaVariant) -> String {
    match schema {
        SchemaVariant::Unit => "{ kind: \"unit\" }".into(),
        SchemaVariant::Newtype(inner) => format!("{{ kind: \"newtype\", value: {} }}", schema_to_ts(inner)),
        SchemaVariant::Tuple(items) => format!("{{ kind: \"tuple\", items: [{}] }}", items.iter().map(schema_to_ts).collect::<Vec<_>>().join(", ")),
        SchemaVariant::Object { fields, deny_unknown_fields } => {
            let fields = fields.iter().map(schema_field_to_ts).collect::<Vec<_>>();
            format!("{{ kind: \"object\", fields: [{}], denyUnknownFields: {deny_unknown_fields} }}", fields.join(", "))
        }
    }
}

