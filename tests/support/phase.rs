#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Load,
    Analyze,
    Prepare,
    Execute,
    FileAccess,
    Validate,
    Apply,
    Save,
}
