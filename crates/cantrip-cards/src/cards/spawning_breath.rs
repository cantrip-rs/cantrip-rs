use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Spawning Breath deals 1 damage to any target. Create a 0/1 colorless Eldrazi Spawn creature token. It has "Sacrifice this
/// token: Add {C}."" (CR 120.3, 111.1, 608.2b): the damage is dealt if the target is still legal, then the Spawn is made. With its
/// only target illegal the spell does nothing at all, so no token is made.
fn one_damage_to_any_target_then_create_spawn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<1>(g, item)?;
    g.end_sentence();
    tokens::create_an_eldrazi_spawn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], one_damage_to_any_target_then_create_spawn),
    ..oracle::SPAWNING_BREATH
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
