use cantrip_api::*;
use cantrip_mechanics::{kicker, statics};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}{U}")),
    enters: Some(kicker::enters_with_plus_one_counters_if_kicked::<2>),
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        kicker::keywords_if_kicked::<{ Keywords::of(&[Keyword::Flying]).0 }>,
        "If this creature was kicked, it enters with two +1/+1 counters on it and with flying.",
    )
    .own()],
    ..oracle::FAERIE_SQUADRON
};
