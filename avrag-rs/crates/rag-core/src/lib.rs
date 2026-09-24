pub mod test_doubles;
pub mod context;
pub mod merge;
pub mod ports;
pub mod retrieval; // export retrieval functions
pub mod runtime;

pub use merge::{
    adjacent_merge_enabled, adjacent_merge_shortlist_longlist, cut_top_k,
    finalize_evidence_package, hydrate_cursors_from_store, ADJACENT_MERGE_PULL_BUDGET,
    ADJACENT_MERGE_RADIUS,
};
pub use ports::{CachePort, ContentStore, ContentStoreError, IndexedChunk};
pub use retrieval::ScoredChunk;
pub use runtime::{RagConfig, RagRuntime, RetrievalDataPlane};
