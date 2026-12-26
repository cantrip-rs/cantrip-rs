use cantrip_api::*;
use cantrip_mechanics::kicker;
use cantrip_oracle as oracle;

/// "This creature can't block." (CR 604.1): not a keyword in the content JSON, so it is written here.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    kicker: kicker(mana("{4}")),
    enters: Some(kicker::enters_with_plus_one_counters_if_kicked::<1>),
    ..oracle::KAVU_AGGRESSOR
};
