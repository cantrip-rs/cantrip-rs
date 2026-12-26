use cantrip_api::*;
use cantrip_mechanics::kicker;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{G}")),
    enters: Some(kicker::enters_with_plus_one_counters_and_keywords_if_kicked::<3, { Keywords::of(&[Keyword::Trample]).0 }>),
    ..oracle::KAVU_TITAN
};
