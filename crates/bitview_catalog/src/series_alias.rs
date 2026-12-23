use crate::TreeNode;

/// A released series id and tree place that a series answers to now: the same series (the same
/// meaning and unit) under the id and at the path it was released with. Kept for good: only a
/// change of meaning or unit removes one, with notice.
///
/// The id resolves to `target` unless the two are equal (an id that only moved in the tree), and
/// the clients keep the path, marked deprecated; an id without a path of its own in the clients has
/// none ([`Self::server_only`]) and answers on the server alone. A plugin declares its own beside the
/// code naming the targets, so renaming a target carries its aliases along.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeriesAlias {
    /// The keys from the plugin's root to the released place; empty for none.
    pub path: Vec<String>,
    /// The released id.
    pub name: String,
    /// The current id of the same series.
    pub target: String,
}

impl SeriesAlias {
    /// An id with no place in the clients: no released client had it, or its released place is
    /// still its series' own.
    pub fn server_only(name: String, target: String) -> Self {
        Self { path: Vec::new(), name, target }
    }

    /// Every series of a branch renamed whole, `earlier` to `current`: each the branch's place, and
    /// what its series' ids start with. `earlier` is a place in the plugin, `current` one in `tree`,
    /// which is best no larger than the branch (building one takes time at the start). A series added
    /// to the branch since answers by the earlier name too. Panics if the branch isn't there or an id
    /// starts otherwise.
    pub fn branch(
        tree: &TreeNode,
        earlier: (&[&str], &str),
        current: (&[&str], &str),
    ) -> Vec<Self> {
        let node = current.0.iter().fold(tree, |node, key| match node {
            TreeNode::Branch(branch) if branch.contains_key(*key) => &branch[*key],
            _ => panic!("no branch {} for the series aliases {}", current.0.join("."), earlier.1),
        });
        let (earlier_place, earlier) = earlier;
        let current = current.1;
        let mut aliases = Vec::new();
        node.for_each_leaf_at(&mut earlier_place.to_vec(), &mut |path, leaf| {
            let target = leaf.leaf.name.clone();
            let rest = target
                .strip_prefix(current)
                .unwrap_or_else(|| panic!("series {target} doesn't start with {current}"));
            let name = format!("{earlier}{rest}");
            let path = path.iter().map(|&key| key.to_owned()).collect();
            aliases.push(Self { path, name, target });
        });
        aliases
    }
}
