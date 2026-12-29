use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_from_your_graveyard),
        effects::damage_first_target::<2>,
        "Whenever you cast a spell from your graveyard, this enchantment deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::BURNING_VENGEANCE
};
