use cantrip_api::*;
use cantrip_mechanics::dash;
use cantrip_oracle as oracle;

/// "Flying" (CR 702.9a) and "This creature can't block." (CR 509.1a): the keyword list is written out here because the
/// struct update below would otherwise replace the Flying that the content JSON gives.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Flying, Keyword::CantBlock]),
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{1}{B}"), "Dash {1}{B}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::RECKLESS_IMP
};
