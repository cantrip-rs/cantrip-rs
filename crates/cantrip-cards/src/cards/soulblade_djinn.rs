use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST,
        effects::creatures_you_control_get::<1, 1>,
        "Whenever you cast a noncreature spell, creatures you control get +1/+1 until end of turn.",
    ),
    ],
    ..oracle::SOULBLADE_DJINN
};
