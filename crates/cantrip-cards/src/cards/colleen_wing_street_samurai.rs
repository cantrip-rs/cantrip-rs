use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOU_CAST_A_SPELL_THAT_TARGETS_A_CREATURE_YOU_CONTROL;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOU_CAST_A_SPELL_THAT_TARGETS_A_CREATURE_YOU_CONTROL,
        effects::plus_one_counter_on_this_and_scry::<1>,
        "Whenever you cast a spell that targets a creature you control, put a +1/+1 counter on Colleen Wing. Scry 1.",
    )],
    ..oracle::COLLEEN_WING_STREET_SAMURAI
};
