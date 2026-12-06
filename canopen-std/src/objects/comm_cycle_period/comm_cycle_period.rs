use std::time::Duration;

/// 0x1006: Communication cycle period
#[derive(Clone, Debug, Default)]
pub struct CommCyclePeriod {
    /// Communication cycle period
    pub period: Duration,
}

impl CommCyclePeriod {
    /// Index in CiA302
    pub const INDEX: u16 = 0x1006;

    /// Name in CiA302
    pub const NAME: &str = "Communication cycle period";
}
