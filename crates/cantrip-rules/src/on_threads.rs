//! Runs a test's independent cases on several threads.

/// How many threads: a case is always checked after the same ones, on whatever machine, as what the layers check of themselves
/// (`layers::cross_check`) goes by how many answers their thread has given.
const THREADS: usize = 8;

/// What `check` gives of each of `cases`, in their order. A case that panics fails the test with its own message.
pub(crate) fn each<T: Sync, R: Send>(cases: &[T], check: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let check = &check;
    let mut results: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS).map(|n| scope.spawn(move || cases.iter().skip(n).step_by(THREADS).map(check).collect::<Vec<R>>())).collect();
        // All are waited for before one's panic goes on.
        let ended: Vec<_> = threads.into_iter().map(|thread| thread.join()).collect();
        ended.into_iter().map(|results| results.unwrap_or_else(|panic| std::panic::resume_unwind(panic)).into_iter()).collect()
    });
    (0..cases.len()).map(|i| results[i % THREADS].next().expect("one of each case")).collect()
}

#[test]
fn each_case_is_checked_once_and_answered_in_order() {
    for n in [0, 1, 7, 8, 9, 100] {
        let checked = std::sync::atomic::AtomicUsize::new(0);
        let cases: Vec<usize> = (0..n).collect();
        let squares = each(&cases, |&i| {
            checked.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            i * i
        });
        assert_eq!(squares, cases.iter().map(|i| i * i).collect::<Vec<_>>());
        assert_eq!(checked.into_inner(), n);
    }
}

#[test]
#[should_panic(expected = "case 13")]
fn a_case_that_fails_fails_the_test_with_its_message() {
    each(&(0..20).collect::<Vec<_>>(), |i| assert!(*i != 13, "case {i}"));
}
