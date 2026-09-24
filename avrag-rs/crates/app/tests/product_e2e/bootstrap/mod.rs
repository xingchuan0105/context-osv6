//! Shared E2E bootstrap: Docker PG/Redis and worker binary discovery.

pub use crate::product_e2e::setup::{
    SharedPostgres, acquire_shared_postgres, create_temp_object_store, find_worker_binary,
    load_fixture, mime_type_for_filename, release_shared_postgres, start_postgres, start_redis,
};
