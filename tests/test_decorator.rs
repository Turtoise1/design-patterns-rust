
use design_patterns_rust::decorator::*;

#[test]
fn test_process_with_worker() {
    let process = Process::new("test".to_string(), 1000);
    let worker = ProcessWithWorker::new(process);
    worker.run();
    assert_eq!(worker.name(), "test");
    assert_eq!(worker.duration(), 1000);
}
