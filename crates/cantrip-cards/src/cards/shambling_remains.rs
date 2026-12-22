use cantrip_api::*;
use cantrip_mechanics::unearth;
use cantrip_oracle as oracle;

/// "This creature can't block." (CR 509.1a): the keyword stops it from being declared as a blocker.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[unearth::ability(mana("{B}{R}"), "Unearth {B}{R}")],
    delayed: &[unearth::EXILE],
    ..oracle::SHAMBLING_REMAINS
};
