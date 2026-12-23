use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Searing Barb deals 2 damage to any target. If it's a creature, it can't block this turn. Incubate 1."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target_and_a_creature_cant_block_this_turn::<2>(g, item)?;
    tokens::incubate_n::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effect),
    ..oracle::SEARING_BARB
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
