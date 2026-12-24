use std::fmt::Write;

use crate::{
    ClientConstants, IndexSetPattern, address_payload_lengths, calendars, format_json,
    index_to_field_name, name_constants,
};

pub(crate) fn generate_class_constants(output: &mut String) {
    let constants = ClientConstants::collect();

    writeln!(output, "    VERSION = \"{}\"\n", constants.version).unwrap();
    write_class_const(output, "INDEXES", &format_json(&constants.indexes));
    write_class_const(
        output,
        "POOL_SLUG_TO_NAME",
        &format_json(&constants.pool_map),
    );

    // Unlike JavaScript's, Python's name-table keys stay snake_case.
    for (name, value) in name_constants() {
        write_class_const(output, name, &format_json(&value));
    }
}

fn write_class_const(output: &mut String, name: &str, json: &str) {
    for (i, line) in json.lines().enumerate() {
        if i > 0 {
            output.push('\n');
        }
        output.push_str("    ");
        if i == 0 {
            write!(output, "{name} = ").unwrap();
        }
        output.push_str(line);
    }
    output.push_str("\n\n");
}

/// The fixed runtime (`runtime.py`: base client, series data and endpoint classes) after the
/// server's tables it reads.
pub(crate) fn generate_runtime(output: &mut String) {
    let calendars: String = calendars()
        .into_iter()
        .map(|(index, (unit, size, phase))| {
            format!("    '{index}': ('{unit}', {size}, {phase}),\n")
        })
        .collect();
    let payload_lengths: String = address_payload_lengths()
        .map(|(output_type, len)| format!("    '{output_type}': {len},\n"))
        .collect();
    write!(
        output,
        "# Each date-based index's buckets as (unit, size, phase): bucket i starts i * size - phase units
# after 2009-01-01 UTC, except that a month calendar's bucket 0 starts at January 2009.
_CALENDARS: Dict[str, Tuple[str, int, int]] = {{
{calendars}}}

# Each address type's payload length in bytes.
_ADDRESS_PAYLOAD_LENGTHS: Dict[str, int] = {{
{payload_lengths}}}


"
    )
    .unwrap();
    output.push_str(include_str!("runtime.py"));
}

pub(crate) fn generate_index_accessors(output: &mut String, patterns: &[IndexSetPattern]) {
    for (i, pattern) in patterns.iter().enumerate() {
        let indexes: Vec<String> = pattern.indexes.iter().map(|index| format!("'{}'", index.name())).collect();
        // Single-element tuple needs trailing comma
        let comma = if indexes.len() == 1 { "," } else { "" };
        writeln!(output, "_i{} = ({}{comma})", i + 1, indexes.join(", ")).unwrap();
    }
    writeln!(output).unwrap();

    writeln!(
        output,
        r#"def _endpoint(c: BitviewClient, n: str, i: Index) -> Union[SeriesEndpoint[Any], DateSeriesEndpoint[Any]]:
    """The endpoint for any index: with date helpers for a date-based one."""
    return DateSeriesEndpoint(c, n, i) if i in _CALENDARS else SeriesEndpoint(c, n, i)
"#
    )
    .unwrap();

    for (i, pattern) in patterns.iter().enumerate() {
        let (name, i) = (&pattern.name, i + 1);
        write!(
            output,
            "class _{name}By(Generic[T]):
    def __init__(self, c: BitviewClient, n: str): self._c, self._n = c, n
"
        )
        .unwrap();
        for index in &pattern.indexes {
            let method = index_to_field_name(index);
            let endpoint = if index.is_date_based() { "DateSeriesEndpoint" } else { "SeriesEndpoint" };
            let value = if pattern.missing.contains(index) { "Optional[T]" } else { "T" };
            writeln!(
                output,
                "    def {method}(self) -> {endpoint}[{value}]: return {endpoint}(self._c, self._n, '{}')",
                index.name()
            )
            .unwrap();
        }
        // A dynamic index may be any of them: the weakest type.
        let any = if pattern.missing.is_empty() { "T" } else { "Optional[T]" };
        write!(
            output,
            "
class {name}(Generic[T]):
    by: _{name}By[T]
    def __init__(self, c: BitviewClient, n: str): self._n, self.by = n, _{name}By(c, n)
    @property
    def name(self) -> str: return self._n
    def indexes(self) -> List[str]: return list(_i{i})
    def get(self, index: Index) -> Optional[Union[SeriesEndpoint[{any}], DateSeriesEndpoint[{any}]]]: return _endpoint(self.by._c, self._n, index) if index in _i{i} else None

"
        )
        .unwrap();
    }
}
