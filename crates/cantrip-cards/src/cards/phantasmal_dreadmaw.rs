use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Trample",
    ],
    abilities: &[
        triggered(
            triggers::THIS_BECOMES_THE_TARGET_OF_A_SPELL_OR_ABILITY,
            effects::sacrifice_self,
            "When this creature becomes the target of a spell or ability, sacrifice it.",
        ),
    ],
    ..oracle::PHANTASMAL_DREADMAW
};
