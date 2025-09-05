## Summary of Changes

This PR implements the `vfs_pin()` and `vfs_evict()` methods in the `RcloneRcClient` to support the new VFS cache management endpoints. These methods will allow external control over the VFS cache once the corresponding endpoints are implemented in rclone.

### Highlights

* **New VFS Cache Management Endpoints**: Implemented `vfs_pin()` and `vfs_evict()` methods in `RcloneRcClient` to support new VFS cache management endpoints, allowing programmatic control over the VFS cache.
* **Documentation and Examples**: Updated `README.md` and `docs/api.md` with usage examples, parameter details, and return types for the new `vfs_pin()` and `vfs_evict()` methods.
* **Comprehensive Testing**: Added a new test file, `test_vfs_pinning_evicting.py`, with unit tests for both `vfs_pin()` and `vfs_evict()` methods, covering successful responses and error handling.
* **Data Models**: Added data models (`VfsPinResponse` and `VfsEvictResponse`) for the new API responses to align with existing client design.
* **Cache Management**: Fixed caching issues by modifying the `_post` method to accept a `no_cache` flag and having `vfs_pin`/`vfs_evict` call it with `no_cache=True`. Implemented cache invalidation by clearing the client cache after successful pin/evict operations.
* **Improved Test Coverage**: Added connection error tests to verify that network-level errors are properly mapped to `RcloneConnectionError`. Refactored tests with pytest fixtures and constants to reduce code duplication.

Fixes #13
