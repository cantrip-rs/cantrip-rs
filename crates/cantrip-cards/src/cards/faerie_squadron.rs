use cantrip_api::*;
use cantrip_mechanics::kicker;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{U}")),
    enters: Some(kicker::enters_with_plus_one_counters_and_keywords_if_kicked::<2, { Keywords::of(&[Keyword::Flying]).0 }>),
    ..oracle::FAERIE_SQUADRON
};
