use cantrip_api::*;
use cantrip_mechanics::morph;
use cantrip_oracle as oracle;

/// "This creature can't block." (CR 509.1b): the restriction is the keyword the engine reads. Morph {4}{R} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{4}{R}")), "Morph {4}{R}")],
    keywords: Keywords::of(&[Keyword::CantBlock]),
    ..oracle::CHARGING_SLATEBACK
};
