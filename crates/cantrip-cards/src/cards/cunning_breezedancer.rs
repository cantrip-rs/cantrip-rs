use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::NONCREATURE_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(NONCREATURE_SPELL_YOU_CAST, effects::this_gets::<2, 2>, "Whenever you cast a noncreature spell, this creature gets +2/+2 until end of turn."),
    ],
    ..oracle::CUNNING_BREEZEDANCER
};
