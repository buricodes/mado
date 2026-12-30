use std::fmt::Display;

pub fn report<T, E: Display>(doing: &str, result: Result<T, E>) -> Option<T> {
    result.map_err(|problem| eprintln!("Mado could not {doing}: {problem}")).ok()
}
