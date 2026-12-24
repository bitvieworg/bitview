# bitview_plugin_derive

Derives `bitview_plugin::Plugin` for a plugin from `#[plugin(storage = STORAGE)]`
(plus `sheet = Mining` and `group = ".."` for where the Catalog shows its series: without a
sheet, under the plugin's own name; `also = ALSO` for what people call its series or ask of them, a table of
ids and sentences, what a series isn't after a blank line; `aliases = path::to_fn()` for a plugin whose released series ids moved, and
`retired = path::to_fn()` for one whose series stopped serving longer periods),
and `bitview_plugin::PluginSet` for statically composed Bitview plugins (both
re-exported by `bitview_plugin` under its `derive` feature).

`PluginSet` field attributes:

- `#[plugin_set(flatten)]` visits a nested composition's plugins.
- `#[plugin_set(skip)]` excludes non-plugin state.
- `#[plugin_set(has = path::HasX<M>)]` implements a plugin's capability trait,
  whose accessor is named after the field.

## License

MIT
