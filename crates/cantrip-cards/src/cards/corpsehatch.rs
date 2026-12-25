use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature. Create two 0/1 colorless Eldrazi Spawn creature tokens. They have "Sacrifice this token:
/// Add {C}."" (CR 701.8a, 111.1, 608.2b): the target is destroyed, then the two Spawn are made under the caster's control. With
/// its only target illegal the spell does nothing at all, so no tokens are made.
fn destroy_nonblack_creature_then_create_two_spawns(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    tokens::create_eldrazi_spawns::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], destroy_nonblack_creature_then_create_two_spawns),
    ..oracle::CORPSEHATCH
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
