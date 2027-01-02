use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_historic_spell),
        effects::damage_first_target::<3>,
        "Whenever you cast a historic spell, Surtr deals 3 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::SURTR_FIERY_J_TUN
};
