#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Recruiting,

    /// The battle is being generated, which can take minutes, so the round is claimed by the task
    /// generating it and closed to everything else in the meantime.
    Fighting,

    Finished,
}
