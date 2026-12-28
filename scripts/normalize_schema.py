#!/usr/bin/env python3
"""normalize the nautobot openapi schema so openapi-generator emits usable rust.

usage: normalize_schema.py <schema.json> <normalized.json>
"""
import copy
import json
import re
import sys

anchor_re = re.compile(r'<a href="(https?://[^"]+)"[^>]*>([^<]+)</a>')
url_re = re.compile(r'(?<!<)(https?://[^\s<>()]+)(?P<punct>[)\].,;:]?)')

def sanitize_doc_text(text: str) -> str:
    text = anchor_re.sub(r'\2 (<\1>)', text)
    text = text.replace("<id>", "{id}")

    def wrap_url(match: re.Match) -> str:
        url = match.group(1)
        punct = match.group("punct") or ""
        return f"<{url}>{punct}"

    return url_re.sub(wrap_url, text)

def drop_readonly_required(obj: dict) -> None:
    required = obj.get("required")
    props = obj.get("properties")
    if not isinstance(required, list) or not isinstance(props, dict):
        return
    filtered = []
    for name in required:
        prop = props.get(name)
        if isinstance(prop, dict) and prop.get("readOnly") is True:
            continue
        filtered.append(name)
    obj["required"] = filtered

def drop_integer_enums(obj: dict) -> None:
    if obj.get("type") != "integer":
        return
    enum = obj.get("enum")
    if not isinstance(enum, list):
        return
    if not enum or not all(isinstance(item, int) for item in enum):
        return
    obj.pop("enum", None)
    obj.pop("x-spec-enum-id", None)

def simplify_oneof_strings(obj: dict) -> None:
    """simplify oneOf containing only string types to a plain string."""
    one_of = obj.get("oneOf")
    if not isinstance(one_of, list):
        return
    if all(isinstance(v, dict) and v.get("type") == "string" for v in one_of):
        obj.pop("oneOf", None)
        obj["type"] = "string"

def integer_content_type_ids(obj: dict) -> None:
    """give references to a content type the integer id nautobot sends."""
    props = obj.get("properties")
    if not isinstance(props, dict):
        return
    for name, prop in props.items():
        if not name.endswith("content_type") or not isinstance(prop, dict):
            continue
        ref_props = prop.get("properties")
        if isinstance(ref_props, dict) and "oneOf" in ref_props.get("id", {}):
            ref_props["id"] = {"type": "integer"}

def collapse_oneof_uuid_or_integer(obj: dict) -> None:
    """collapse the uuid-or-integer id of nested references to the uuid."""
    one_of = obj.get("oneOf")
    uuid = {"type": "string", "format": "uuid"}
    if not isinstance(one_of, list) or len(one_of) != 2:
        return
    if uuid not in one_of or {"type": "integer"} not in one_of:
        return
    obj.pop("oneOf")
    obj.update(uuid)

def enum_paired_with(obj: dict, marker: str, schemas: dict):
    """return the schema a two-branch oneOf pairs with a `$ref` to `marker`, if any."""
    one_of = obj.get("oneOf")
    marker_ref = {"$ref": f"#/components/schemas/{marker}"}
    if not isinstance(one_of, list) or len(one_of) != 2 or marker_ref not in one_of:
        return None
    other = one_of[1 - one_of.index(marker_ref)]
    if not isinstance(other, dict) or set(other) != {"$ref"}:
        return None
    return schemas.get(other["$ref"].rsplit("/", 1)[-1])

def collapse_oneof_blank_enum(obj: dict, schemas: dict) -> None:
    """inline a oneOf of a string enum and BlankEnum as one string enum that admits ""."""
    target = enum_paired_with(obj, "BlankEnum", schemas)
    if not isinstance(target, dict) or target.get("type") != "string":
        return
    values = target.get("enum")
    if not isinstance(values, list):
        return
    obj.pop("oneOf")
    obj["type"] = "string"
    obj["enum"] = values + ([] if "" in values else [""])

def collapse_oneof_null_enum(obj: dict, schemas: dict) -> None:
    """collapse a oneOf of an integer enum and NullEnum to a nullable integer."""
    target = enum_paired_with(obj, "NullEnum", schemas)
    if not isinstance(target, dict) or target.get("type") != "integer":
        return
    obj.pop("oneOf")
    obj["type"] = "integer"
    obj["nullable"] = True

def flatten_nested_arrays(obj: dict) -> None:
    """flatten nested array types (array of arrays) to single-level arrays."""
    if obj.get("type") != "array":
        return
    items = obj.get("items")
    if not isinstance(items, dict):
        return
    if items.get("type") == "array":
        inner_items = items.get("items", {})
        obj["items"] = inner_items

def model_file(name: str) -> str:
    """the model file name the rust generator derives from a schema name."""
    name = re.sub(r"([A-Z]+)([A-Z][a-z][a-z]+)", r"\1_\2", name)
    return re.sub(r"([a-z\d])([A-Z])", r"\1_\2", name).lower()

def hoist_shadowing_choices(schemas: dict) -> None:
    """hoist inline choice objects whose generated model would overwrite a component's."""
    taken = {model_file(name) for name in schemas}
    for name, schema in list(schemas.items()):
        props = schema.get("properties")
        if not isinstance(props, dict):
            continue
        for prop, value in props.items():
            if not isinstance(value, dict) or set(value.get("properties", ())) != {"value", "label"}:
                continue
            if model_file(f"{name}_{prop}") in taken:
                hoisted = f"{name}_{prop}_choice"
                schemas[hoisted] = value
                props[prop] = {"$ref": f"#/components/schemas/{hoisted}"}

def correct_mistyped_properties(schemas: dict) -> None:
    """correct properties whose schema doesn't match what nautobot sends."""
    # the server sends a short reference, not the whole user the schema names.
    # without readOnly it shares the generated model of the other user references.
    response = schemas["ApprovalWorkflowStageResponse"]
    user = schemas["ApprovalWorkflow"]["properties"]["user"]
    response["properties"]["user"] = copy.deepcopy(user)
    response["required"] = [name for name in response["required"] if name != "user"]
    # an ipv6 range holds up to 2^128 addresses, more than any integer format fits.
    size = schemas["IPAddressRange"]["properties"]["size"]
    size.update({"type": "number", "format": "double"})

def normalize(obj, schemas: dict):
    if isinstance(obj, dict):
        drop_readonly_required(obj)
        drop_integer_enums(obj)
        simplify_oneof_strings(obj)
        integer_content_type_ids(obj)
        collapse_oneof_uuid_or_integer(obj)
        collapse_oneof_blank_enum(obj, schemas)
        collapse_oneof_null_enum(obj, schemas)
        flatten_nested_arrays(obj)
        for key, value in obj.items():
            if key == "enum" and isinstance(value, list):
                obj[key] = ["none" if item == "---------" else item for item in value]
            elif key in {"description", "summary", "title"} and isinstance(value, str):
                obj[key] = sanitize_doc_text(value)
            else:
                normalize(value, schemas)
    elif isinstance(obj, list):
        for item in obj:
            normalize(item, schemas)


def main() -> None:
    src, dst = sys.argv[1], sys.argv[2]
    with open(src, "r", encoding="utf-8") as handle:
        data = json.load(handle)
    schemas = data.get("components", {}).get("schemas", {})
    hoist_shadowing_choices(schemas)
    correct_mistyped_properties(schemas)
    normalize(data, schemas)
    with open(dst, "w", encoding="utf-8") as handle:
        json.dump(data, handle, ensure_ascii=True)


if __name__ == "__main__":
    main()
