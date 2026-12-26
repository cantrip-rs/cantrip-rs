use cantrip_api::*;
use cantrip_mechanics::{kicker, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{G}")),
    enters: Some(kicker::enters_with_plus_one_counters_if_kicked::<3>),
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        kicker::keywords_if_kicked::<{ Keywords::of(&[Keyword::Trample]).0 }>,
        "If this creature was kicked, it enters with three +1/+1 counters on it and with trample.",
    )
    .own()],
    ..oracle::KAVU_TITAN
};
