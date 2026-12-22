use cantrip_api::*;
use cantrip_mechanics::replacements::CREATURE_EXILED_INSTEAD_OF_DYING;
use cantrip_mechanics::{effects, foretell};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::damage_each_creature_exile_those_that_would_die::<2>),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{R}")),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If a creature dealt damage this way would die this turn, exile it instead.")],
    ..oracle::CRUSH_THE_WEAK
};
