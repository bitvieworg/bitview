use std::fmt::Write;

use crate::{
    Endpoint, Parameter, Ty, client_methods, escape_python_keyword,
    generators::{SERIES_ITEM, normalize_return_type, write_description},
    to_snake_case,
};

use super::client::generate_class_constants;
use super::types::python_type;

/// A parameter or return type: endpoints quote no reference.
fn api_type(ty: &Ty) -> String {
    python_type(ty, &|_| false)
}

pub(crate) fn generate_main_client(output: &mut String, endpoints: &[Endpoint]) {
    output.push_str(r#"class BitviewClient(BitviewClientBase):
    """A method per API endpoint, and the typed series tree."""

"#);
    generate_class_constants(output);
    output.push_str(r#"    def __init__(self, base_url: str = 'http://localhost:3110', timeout: float = 30.0):
        super().__init__(base_url, timeout)

    @cached_property
    def series(self) -> SeriesTree:
        return SeriesTree(self, '')

    def series_endpoint(self, series: str, index: Index) -> Union[SeriesEndpoint[Any], DateSeriesEndpoint[Any]]:
        """A series by a name known only at runtime; `series` has the typed paths."""
        return _endpoint(self, series, index)

    def index_to_date(self, index: Index, i: int) -> Union[date, datetime]:
        """The start of bucket `i`: a UTC datetime for sub-daily indexes, a date otherwise."""
        return _index_to_date(index, i)

    def date_to_index(self, index: Index, d: Union[date, datetime]) -> int:
        """The floor index (latest index whose date is <= the given date)."""
        return _date_to_index(index, d)

    @staticmethod
    def address_payload_hash_prefix(payload: Union[bytes, bytearray, memoryview], nibbles: int) -> str:
        """Compute the RapidHash v3 hash-prefix for raw address payload bytes."""
        return address_payload_hash_prefix(payload, nibbles)

    def get_address_payload_hash_prefix_matches(
        self,
        address_type: AddressOutputType,
        payload: Union[bytes, bytearray, memoryview],
        nibbles: int,
    ) -> AddressHashPrefixMatches:
        """Fetch address hash-prefix matches from raw payload bytes matching address_type length."""
        _validate_address_payload_for_type(address_type, payload)
        return self.get_address_hash_prefix_matches(address_type, address_payload_hash_prefix(payload, nibbles))

"#);
    generate_api_methods(output, endpoints);
}

fn generate_api_methods(output: &mut String, endpoints: &[Endpoint]) {
    for endpoint in &client_methods(endpoints, "none") {
        let method_name = to_snake_case(&endpoint.operation_id);
        let response = endpoint.response_kind.ty();
        let base_return_type = response.map_or_else(
            || "bytes".to_owned(),
            |ty| normalize_return_type(&api_type(ty)),
        );

        let return_type = if endpoint.supports_csv {
            format!("Union[{}, str]", base_return_type)
        } else {
            base_return_type
        };

        let params = build_method_params(endpoint);
        writeln!(output, "    def {method_name}(self{params}) -> {return_type}:").unwrap();

        match (&endpoint.summary, &endpoint.description) {
            (Some(summary), Some(desc)) if summary != desc => {
                writeln!(output, "        \"\"\"{}.", summary.trim_end_matches('.')).unwrap();
                writeln!(output).unwrap();
                write_description(output, desc, "        ", "");
            }
            (Some(summary), _) => {
                writeln!(output, "        \"\"\"{}", summary).unwrap();
            }
            (None, Some(desc)) => {
                let mut lines = desc.lines();
                if let Some(first) = lines.next() {
                    writeln!(output, "        \"\"\"{}", first).unwrap();
                }
                for line in lines {
                    if line.is_empty() {
                        writeln!(output).unwrap();
                    } else {
                        writeln!(output, "        {}", line).unwrap();
                    }
                }
            }
            (None, None) => {
                write!(output, "        \"\"\"").unwrap();
            }
        }
        writeln!(output, "\n        Endpoint: `{} {}`\"\"\"", endpoint.method, endpoint.path).unwrap();

        let path = build_path_template(&endpoint.path, &endpoint.path_params);

        let is_post = endpoint.method == "POST";
        let fetch_method = match (is_post, &endpoint.response_kind) {
            (false, _) if endpoint.returns_binary() => "get",
            (false, _) if endpoint.no_content => "get_json_or_none",
            (false, _) if endpoint.returns_json() => "get_json",
            (false, _) => "get_text",
            (true, _) if endpoint.returns_binary() => "post",
            (true, _) if endpoint.returns_json() => "post_json",
            (true, _) => "post_text",
        };

        // A body goes as its declared media type, a JSON one serialized.
        let body_arg = match endpoint.request_body.as_ref().filter(|_| is_post) {
            Some(body) if body.is_json() => format!(", json.dumps(body), '{}'", body.content_type),
            Some(body) => format!(", body, '{}'", body.content_type),
            None => String::new(),
        };

        // Series data gets the same helpers however it is fetched.
        let (wrap_prefix, wrap_suffix) = if endpoint.response_kind.text_is_numeric() {
            ("int(", ")")
        } else if response.is_some_and(|ty| ty.is_ref("SeriesData")) {
            ("_series_data(", ")")
        } else if matches!(response, Some(Ty::List(item)) if item.is_ref(SERIES_ITEM)) {
            ("[_series_item(raw) for raw in ", "]")
        } else {
            ("", "")
        };

        let target = if !endpoint.query_params.is_empty() {
            writeln!(output, "        params: List[Tuple[str, Any]] = []").unwrap();
            for param in &endpoint.query_params {
                // Use safe name for Python variable, original name for API query parameter
                let (value, name) = (escape_python_keyword(&param.arg), &param.name);
                let line = match (&param.ty, param.required) {
                    (Ty::List(_), true) => format!("for _v in {value}: params.append(('{name}', _v))"),
                    (Ty::List(_), false) => format!("for _v in ({value} or []): params.append(('{name}', _v))"),
                    (_, true) => format!("params.append(('{name}', {value}))"),
                    (_, false) => format!("if {value} is not None: params.append(('{name}', {value}))"),
                };
                writeln!(output, "        {line}").unwrap();
            }
            write!(
                output,
                r#"        query = urlencode(params)
        path = f'{path}{{"?" + query if query else ""}}'
"#
            )
            .unwrap();
            if endpoint.supports_csv {
                output.push_str("        if format == 'csv':\n            return self.get_text(path)\n");
            }
            "path".to_owned()
        } else if endpoint.path_params.is_empty() {
            format!("'{path}'")
        } else {
            format!("f'{path}'")
        };
        writeln!(output, "        return {wrap_prefix}self.{fetch_method}({target}{body_arg}){wrap_suffix}\n").unwrap();
    }
}

fn build_method_params(endpoint: &Endpoint) -> String {
    let mut params = String::new();
    // Path params are always required
    for param in &endpoint.path_params {
        let safe_name = escape_python_keyword(&param.arg);
        let py_type = api_type(&param.ty);
        write!(params, ", {}: {}", safe_name, py_type).unwrap();
    }
    if let Some(body) = &endpoint.request_body {
        let py_type = api_type(&body.ty);
        if body.required {
            write!(params, ", body: {}", py_type).unwrap();
        } else {
            write!(params, ", body: Optional[{}] = None", py_type).unwrap();
        }
    }
    // Query parameters are named: adding one never shifts a caller's other arguments.
    if !endpoint.query_params.is_empty() {
        params.push_str(", *");
    }
    for param in &endpoint.query_params {
        let safe_name = escape_python_keyword(&param.arg);
        let py_type = api_type(&param.ty);
        if param.required {
            write!(params, ", {}: {}", safe_name, py_type).unwrap();
        } else {
            write!(params, ", {}: Optional[{}] = None", safe_name, py_type).unwrap();
        }
    }
    params
}

/// The path as an f-string body, each parameter percent-encoded as one segment.
fn build_path_template(path: &str, path_params: &[Parameter]) -> String {
    let mut result = path.to_string();
    for param in path_params {
        let placeholder = format!("{{{}}}", param.name);
        let safe_name = escape_python_keyword(&param.arg);
        let interpolation = format!("{{_segment({})}}", safe_name);
        result = result.replace(&placeholder, &interpolation);
    }
    result
}
