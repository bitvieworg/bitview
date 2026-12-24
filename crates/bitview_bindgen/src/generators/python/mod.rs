mod api;
pub(crate) mod client;
mod tree;
pub(crate) mod types;

use std::{collections::BTreeSet, io, path::Path};

use super::write_if_changed;
use crate::{Endpoint, IndexSetPattern, TypeSchemas, model::Model};

const HEAD: &str = "# Auto-generated Bitview Python client
# Do not edit manually

from __future__ import annotations
from dataclasses import dataclass, fields
from functools import cached_property
from importlib import import_module
from typing import TypeVar, Generic, Any, Callable, Dict, Optional, List, Iterator, Literal, TypedDict, Union, Protocol, Tuple, TYPE_CHECKING
from http.client import HTTPException, HTTPSConnection, HTTPConnection
from urllib.parse import quote, urlencode, urlparse
from time import monotonic
from datetime import date, datetime, timedelta, timezone
import gzip
import json
import re
import warnings

if TYPE_CHECKING:
    import pandas as pd  # type: ignore[import-not-found]
    import polars as pl  # type: ignore[import-not-found]

T = TypeVar('T')

";

pub(crate) fn generate_python_client(
    model: &Model,
    shape_names: &[String],
    accessors: &[IndexSetPattern],
    undefined_types: &BTreeSet<String>,
    endpoints: &[Endpoint],
    schemas: &TypeSchemas,
    output_path: &Path,
) -> io::Result<()> {
    let mut output = String::from(HEAD);
    types::generate_type_definitions(&mut output, schemas);
    client::generate_runtime(&mut output);
    client::generate_index_accessors(&mut output, accessors);
    tree::generate_tree(&mut output, model, shape_names, accessors, undefined_types);
    api::generate_main_client(&mut output, endpoints);

    output.truncate(output.trim_end().len());
    output.push('\n');
    write_if_changed(output_path, &output)
}
