// The maps and sets of every case: the standard library's, hashed with SipHash as they come, or with
// `foldhash` when the feature `fast` is on.

#[cfg(not(feature = "fast"))]
use std::hash::RandomState;

#[cfg(feature = "fast")]
use foldhash::fast::RandomState;

pub type HashMap<Key, Value> = std::collections::HashMap<Key, Value, RandomState>;
pub type HashSet<Key> = std::collections::HashSet<Key, RandomState>;
