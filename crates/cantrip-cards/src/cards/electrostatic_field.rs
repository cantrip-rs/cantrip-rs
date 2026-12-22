use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            effects::damage_each_opponent_n::<1>,
            "Whenever you cast an instant or sorcery spell, this creature deals 1 damage to each opponent.",
        ),
    ],
    ..oracle::ELECTROSTATIC_FIELD
};
