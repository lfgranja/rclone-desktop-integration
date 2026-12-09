//! Temporary canary: this test MUST fail, proving the CI aggregator turns red.
//! The branch is opened as a throwaway PR and closed without merging.

#[test]
fn planted_failure_canary() {
    assert!(false, "planted failure: the aggregator must report red");
}
