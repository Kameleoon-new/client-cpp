use std::time::Duration;

use kameleoon_core::types::FetchPolicy;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FfiFetchPolicy {
    Always,
    PerSession,
    MaxAge,
}

impl FfiFetchPolicy {
    /// `max_age_millis` is used only by `MaxAge`.
    pub fn into_core(self, max_age_millis: u64) -> FetchPolicy {
        match self {
            Self::Always => FetchPolicy::Always,
            Self::PerSession => FetchPolicy::PerSession,
            Self::MaxAge => FetchPolicy::MaxAge(Duration::from_millis(max_age_millis)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn into_core_maps_every_policy() {
        let cases = [
            (FfiFetchPolicy::Always, 90_000, FetchPolicy::Always),
            (FfiFetchPolicy::PerSession, 90_000, FetchPolicy::PerSession),
            (FfiFetchPolicy::MaxAge, 90_000, FetchPolicy::MaxAge(Duration::from_secs(90))),
            (FfiFetchPolicy::MaxAge, 1, FetchPolicy::MaxAge(Duration::from_millis(1))),
        ];
        for (policy, max_age_millis, expected) in cases {
            assert_eq!(expected, policy.into_core(max_age_millis), "{policy:?}, {max_age_millis} ms");
        }
    }
}
