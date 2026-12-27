use super::Sandbox;

pub fn sandbox<A, C, E>(analyzer: A, controller: C, executor: E) -> Sandbox<A, C, E> {
    Sandbox {
        analyzer,
        controller,
        executor,
    }
}
