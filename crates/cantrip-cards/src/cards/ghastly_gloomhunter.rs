use cantrip_api::*;
use cantrip_mechanics::kicker;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{B}")),
    enters: Some(kicker::enters_with_plus_one_counters_if_kicked::<2>),
    ..oracle::GHASTLY_GLOOMHUNTER
};
