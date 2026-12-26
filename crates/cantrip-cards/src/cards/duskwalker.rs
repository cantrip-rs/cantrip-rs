use cantrip_api::*;
use cantrip_mechanics::kicker;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{B}")),
    enters: Some(kicker::enters_with_plus_one_counters_and_keywords_if_kicked::<2, { Keywords::of(&[Keyword::Fear]).0 }>),
    ..oracle::DUSKWALKER
};
