use std::fmt::Write;

use crate::{
    Endpoint, Parameter, ResponseKind, Ty, VERSION, client_methods, escape_rust_keyword,
    generators::write_description, to_pascal_case, to_snake_case,
};

use super::types::{rust_param_type, rust_type};

/// Clippy's limit on a function's arguments, `self` among them.
const MAX_ARGUMENTS: usize = 7;

pub(crate) fn generate_main_client(output: &mut String, endpoints: &[Endpoint]) {
    for endpoint in &client_methods(endpoints, "none") {
        if let Some(name) = options_name(endpoint) {
            write_options(output, endpoint, &name);
        }
    }
    writeln!(
        output,
        r#"/// A method per API endpoint, and the typed series tree.
pub struct BitviewClient {{
    base: Arc<BitviewClientBase>,
    series: OnceLock<Box<SeriesTree>>,
}}

impl BitviewClient {{
    pub const VERSION: &'static str = "v{VERSION}";

    pub fn new(base_url: impl Into<String>) -> Self {{
        let base = Arc::new(BitviewClientBase::new(base_url));
        Self {{ base, series: OnceLock::new() }}
    }}

    pub fn with_options(options: BitviewClientOptions) -> Self {{
        let base = Arc::new(BitviewClientBase::with_options(options));
        Self {{ base, series: OnceLock::new() }}
    }}

    /// The typed series tree, built on first use.
    pub fn series(&self) -> &SeriesTree {{
        self.series
            .get_or_init(|| Box::new(SeriesTree::build(self.base.clone(), String::new())))
    }}

    /// A series by a name known only at runtime; [`series`](Self::series) has the typed paths.
    pub fn series_endpoint(&self, series: impl Into<SeriesName>, index: Index) -> SeriesEndpoint<serde_json::Value> {{
        SeriesEndpoint::new(
            self.base.clone(),
            Arc::from(series.into().as_str()),
            index,
        )
    }}

    /// Like [`series_endpoint`](Self::series_endpoint) with date selectors; `Err` if the index is
    /// not date-based.
    pub fn date_series_endpoint(&self, series: impl Into<SeriesName>, index: Index) -> Result<DateSeriesEndpoint<serde_json::Value>> {{
        if !index.is_date_based() {{
            return Err(BitviewError::new(format!("{{}} is not a date-based index", index.name())));
        }}
        Ok(SeriesEndpoint::new(
            self.base.clone(),
            Arc::from(series.into().as_str()),
            index,
        ))
    }}
"#
    )
    .unwrap();

    output.push_str(r#"    /// Fetch address hash-prefix matches from raw payload bytes matching `address_type` length.
    pub fn get_address_payload_hash_prefix_matches(&self, address_type: AddressOutputType, payload: &[u8], nibbles: usize) -> Result<AddressHashPrefixMatches> {
        validate_address_payload_for_type(address_type, payload)?;
        let prefix = address_payload_hash_prefix(payload, nibbles)?;
        self.get_address_hash_prefix_matches(address_type, &prefix)
    }

    /// Fetch address hash-prefix matches for a mainnet Bitcoin address.
    pub fn get_address_hash_prefix_matches_for_address(&self, address: &str, nibbles: usize) -> Result<AddressHashPrefixMatches> {
        let hashed = address_hash_prefix(address, nibbles)?;
        self.get_address_hash_prefix_matches(hashed.address_type, &hashed.prefix)
    }

"#);

    generate_api_methods(output, endpoints);

    writeln!(output, "}}").unwrap();
}

fn generate_api_methods(output: &mut String, endpoints: &[Endpoint]) {
    for endpoint in &client_methods(endpoints, "none") {
        generate_method(output, endpoint);
    }
}

fn generate_method(output: &mut String, endpoint: &Endpoint) {
    let post = endpoint.method == "POST";
    let (fetch_method, decode) = fetch(if post { "post" } else { "get" }, endpoint);

    write_method_doc(output, endpoint);

    let mut params = build_method_params(endpoint);
    // A body goes as its declared media type; a JSON one is passed as its JSON text.
    let body_arg = match (post, endpoint.request_body.as_ref()) {
        (false, _) => String::new(),
        (true, Some(body)) => {
            params.push_str(", body: &str");
            format!(", body, \"{}\"", body.content_type)
        }
        (true, None) => ", \"\", \"text/plain\"".to_string(),
    };
    writeln!(
        output,
        "    pub fn {}(&self{params}) -> Result<{}> {{",
        to_snake_case(&endpoint.operation_id),
        build_return_type(endpoint)
    )
    .unwrap();
    if let Some(name) = options_name(endpoint) {
        let fields: Vec<_> = optional_params(endpoint).map(|param| escape_rust_keyword(&param.arg)).collect();
        writeln!(output, "        let {name} {{ {} }} = options;", fields.join(", ")).unwrap();
    }

    let (path, path_args) = build_path_template(endpoint);
    if endpoint.query_params.is_empty() {
        let path = if path_args.is_empty() {
            format!("\"{path}\"")
        } else {
            format!("&format!(\"{path}\"{path_args})")
        };
        writeln!(
            output,
            "        self.base.{fetch_method}({path}{body_arg}){decode}"
        )
        .unwrap();
    } else {
        write_query_assembly(output, endpoint, &path, &path_args);
        if endpoint.supports_csv && !post {
            writeln!(
                output,
                "        if format == Some(Format::CSV) {{
            self.base.get_text(&path).map(FormatResponse::Csv)
        }} else {{
            self.base.{fetch_method}(&path).map(FormatResponse::Json)
        }}"
            )
            .unwrap();
        } else {
            writeln!(
                output,
                "        self.base.{fetch_method}(&path{body_arg}){decode}"
            )
            .unwrap();
        }
    }

    writeln!(output, "    }}\n").unwrap();
}

/// The base client method reading the response, and how its body is decoded: named text is
/// numeric JSON (`Height`) or a string type (`BlockHash`, `Txid`, `Hex`); opaque text stays `String`.
fn fetch(verb: &str, endpoint: &Endpoint) -> (String, &'static str) {
    let (kind, decode) = if endpoint.returns_binary() {
        ("bytes", "")
    } else if endpoint.no_content {
        ("json_or_none", "")
    } else if endpoint.returns_json() || endpoint.response_kind.text_is_numeric() {
        ("json", "")
    } else if matches!(
        endpoint.response_kind,
        ResponseKind::Text { ty: Ty::Ref(_), .. }
    ) {
        ("text", ".and_then(parse_text)")
    } else {
        ("text", "")
    };
    (format!("{verb}_{kind}"), decode)
}

fn build_return_type(endpoint: &Endpoint) -> String {
    let base = endpoint
        .response_kind
        .ty()
        .map_or_else(|| "Vec<u8>".to_owned(), rust_type);
    if endpoint.supports_csv {
        format!("FormatResponse<{}>", base)
    } else {
        base
    }
}

fn write_method_doc(output: &mut String, endpoint: &Endpoint) {
    let description = endpoint
        .description
        .as_ref()
        .filter(|desc| endpoint.summary.as_ref() != Some(desc));
    for text in [endpoint.summary.as_ref(), description]
        .into_iter()
        .flatten()
    {
        write_description(output, text, "    /// ", "    ///");
        writeln!(output, "    ///").unwrap();
    }
    writeln!(
        output,
        "    /// Endpoint: `{} {}`",
        endpoint.method, endpoint.path
    )
    .unwrap();
}

fn write_query_assembly(output: &mut String, endpoint: &Endpoint, path: &str, path_args: &str) {
    writeln!(output, "        let mut query = Vec::new();").unwrap();
    for param in &endpoint.query_params {
        let ident = &escape_rust_keyword(&param.arg);
        let name = &param.name;
        let (list, item) = match &param.ty {
            Ty::List(item) => (true, &**item),
            ty => (false, ty),
        };
        // `Index` displays its variant (`TxIndex`); the server parses its name (`tx_index`).
        let value = |v: &str| {
            if item.is_ref("Index") {
                format!("{v}.name()")
            } else {
                v.to_string()
            }
        };
        if list {
            let v = value("v");
            let values = if param.required {
                ident.to_string()
            } else {
                format!("{ident}.into_iter().flatten()")
            };
            writeln!(
                output,
                "        for v in {values} {{ query.push(query_pair(\"{name}\", {v})); }}"
            )
            .unwrap();
        } else if param.required {
            let v = value(ident);
            writeln!(output, "        query.push(query_pair(\"{name}\", {v}));").unwrap();
        } else {
            let v = value("v");
            writeln!(
                output,
                "        if let Some(v) = {ident} {{ query.push(query_pair(\"{name}\", {v})); }}"
            )
            .unwrap();
        }
    }
    writeln!(output, "        let query_str = if query.is_empty() {{ String::new() }} else {{ format!(\"?{{}}\", query.join(\"&\")) }};").unwrap();
    writeln!(
        output,
        "        let path = format!(\"{}{{}}\"{}, query_str);",
        path, path_args
    )
    .unwrap();
}

fn optional_params(endpoint: &Endpoint) -> impl Iterator<Item = &Parameter> {
    endpoint.query_params.iter().filter(|param| !param.required)
}

/// The struct a method takes its optional parameters in, where one by one they would pass
/// [`MAX_ARGUMENTS`].
fn options_name(endpoint: &Endpoint) -> Option<String> {
    let params = endpoint.path_params.len() + endpoint.query_params.len();
    (1 + params + usize::from(endpoint.request_body.is_some()) > MAX_ARGUMENTS)
        .then(|| format!("{}Options", to_pascal_case(&endpoint.operation_id)))
}

fn write_options(output: &mut String, endpoint: &Endpoint, name: &str) {
    let method = to_snake_case(&endpoint.operation_id);
    let head = "#[derive(Clone, Debug, Default)]\npub struct";
    writeln!(output, "/// The optional parameters of [`BitviewClient::{method}`].\n{head} {name} {{").unwrap();
    for param in optional_params(endpoint) {
        write_description(output, param.description.as_deref().unwrap_or_default(), "    /// ", "    ///");
        writeln!(output, "    pub {}: Option<{}>,", escape_rust_keyword(&param.arg), rust_param_type(&param.ty)).unwrap();
    }
    writeln!(output, "}}\n").unwrap();
}

fn build_method_params(endpoint: &Endpoint) -> String {
    let mut params = String::new();
    for param in &endpoint.path_params {
        let rust_type = rust_param_type(&param.ty);
        write!(
            params,
            ", {}: {}",
            escape_rust_keyword(&param.arg),
            rust_type
        )
        .unwrap();
    }
    for param in &endpoint.query_params {
        let rust_type = rust_param_type(&param.ty);
        let name = escape_rust_keyword(&param.arg);
        if param.required {
            write!(params, ", {}: {}", name, rust_type).unwrap();
        } else if options_name(endpoint).is_none() {
            write!(params, ", {}: Option<{}>", name, rust_type).unwrap();
        }
    }
    params.extend(options_name(endpoint).map(|name| format!(", options: {name}")));
    params
}

/// The path as a format template (`{}` per path parameter) and its format args, in path order:
/// `Index` by name, every other value percent-encoded as one segment.
fn build_path_template(endpoint: &Endpoint) -> (String, String) {
    let mut template = String::new();
    let mut args = String::new();
    let mut rest = endpoint.path.as_str();
    while let Some(open) = rest.find('{') {
        let close = open + rest[open..].find('}').expect("unclosed path parameter");
        let name = &rest[open + 1..close];
        let param = endpoint
            .path_params
            .iter()
            .find(|param| param.name == name)
            .expect("undeclared path parameter");
        let ident = &escape_rust_keyword(&param.arg);
        if param.ty.is_ref("Index") {
            write!(args, ", {ident}.name()").unwrap();
        } else {
            write!(args, ", path_segment({ident})").unwrap();
        }
        template.push_str(&rest[..open]);
        template.push_str("{}");
        rest = &rest[close + 1..];
    }
    template.push_str(rest);
    (template, args)
}
