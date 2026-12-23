use std::{collections::BTreeMap, sync::Arc};

use bitview_error::Result;
use bitview_plugin::{
    BootstrapAction, ComputePlugin, ComputePluginSet, Plugin, PluginSet, UpdateContext,
};
use bitview_primitives::Transaction;
use bitview_query::QueryPluginSet;
use bitview_traversable::{MetadataFragment, Traversable, TreeNode};
use vecdb::{AnyExportableVec, AnyStoredVec, ReadOnlyClone};

/// A plugin that a composition `Base` can be [`Extended`] with.
pub trait Extends<Base>: ComputePlugin {
    /// What the plugin computes from, once everything in `base` has computed.
    fn dependencies(base: &Base) -> Self::Dependencies<'_>;
}

/// A composition and one more plugin, which computes after it and publishes with it. The plugin's
/// series join the catalog under its id; every endpoint of `base` stays. For a second plugin,
/// extend the result.
///
/// Import `base` first: an indexer that starts over removes the data of every other plugin.
pub struct Extended<Base, P> {
    pub base: Base,
    pub plugin: P,
}

impl<Base, P: Extends<Base>> Extended<Base, P> {
    fn compute_plugin(&mut self, context: UpdateContext<'_>) -> Result<()> {
        self.plugin.compute(P::dependencies(&self.base), context)
    }
}

impl<Base: ComputePluginSet, P: Extends<Base>> ComputePluginSet for Extended<Base, P> {
    fn bootstrap_compute(&mut self, context: UpdateContext<'_>) -> Result<BootstrapAction> {
        self.base
            .bootstrap_compute(context)?
            .then_compute(|| self.compute_plugin(context))
    }

    /// Unless the chain moved, the plugin, like the base, is already at its tip.
    fn compute(&mut self, context: UpdateContext<'_>) -> Result<bool> {
        let moved = self.base.compute(context)?;
        if moved {
            self.compute_plugin(context)?;
        }
        Ok(moved)
    }

    fn catch_up(&mut self, context: UpdateContext<'_>) -> Result<bool> {
        self.base.catch_up(context)
    }

    fn commit(&mut self, complete: bool) -> Result<()> {
        self.base.commit(complete)
    }

    fn write_published(&mut self) -> Result<()> {
        self.base.write_published()
    }

    fn warm(&self, txs: &[Arc<Transaction>]) {
        self.base.warm(txs);
    }
}

impl<Base: PluginSet, P: Plugin> PluginSet for Extended<Base, P> {
    fn for_each_plugin<'a>(&'a self, visit: &mut dyn FnMut(&'a dyn Plugin)) {
        self.base.for_each_plugin(visit);
        visit(&self.plugin);
    }
}

impl<Base: QueryPluginSet, P: Plugin + Traversable> QueryPluginSet for Extended<Base, P> {
    type Capabilities = Base::Capabilities;

    fn query_capabilities(&self) -> &Self::Capabilities {
        self.base.query_capabilities()
    }
}

impl<Base: ReadOnlyClone, P: ReadOnlyClone> ReadOnlyClone for Extended<Base, P> {
    type ReadOnly = Extended<Base::ReadOnly, P::ReadOnly>;

    fn read_only_clone(&self) -> Self::ReadOnly {
        Extended {
            base: self.base.read_only_clone(),
            plugin: self.plugin.read_only_clone(),
        }
    }
}

impl<Base: Traversable, P: Plugin + Traversable> Traversable for Extended<Base, P> {
    fn to_tree_node(&self) -> TreeNode {
        let TreeNode::Branch(mut tree) = self.base.to_tree_node() else {
            unreachable!("a composition's tree is a branch");
        };
        tree.merge_field(self.plugin.id().to_string(), self.plugin.to_tree_node());
        TreeNode::Branch(tree)
    }

    fn iter_any_exportable(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.base
            .iter_any_exportable()
            .chain(self.plugin.iter_any_exportable())
    }

    fn iter_any_visible(&self) -> impl Iterator<Item = &dyn AnyExportableVec> {
        self.base
            .iter_any_visible()
            .chain(self.plugin.iter_any_visible())
    }

    fn iter_any_stored_mut(&mut self) -> impl Iterator<Item = &mut dyn AnyStoredVec> {
        self.base
            .iter_any_stored_mut()
            .chain(self.plugin.iter_any_stored_mut())
    }

    fn collect_series_metadata<'a>(
        &'a self,
        path_fragments: &mut Vec<MetadataFragment>,
        metadata: &mut BTreeMap<&'a str, Vec<MetadataFragment>>,
    ) {
        self.base.collect_series_metadata(path_fragments, metadata);
        self.plugin.collect_series_metadata(path_fragments, metadata);
    }
}
