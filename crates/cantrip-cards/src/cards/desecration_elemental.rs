use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice a creature" (CR 701.21a): the controller of this ability sacrifices a creature they control, chosen by them. They
/// are not asked when they control one creature or none, and this creature may be the one sacrificed.
fn sacrifice_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_chosen(g, item.controller, item.object, 1, |chars| chars.is(CardType::Creature))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::A_PLAYER_CASTS_A_SPELL,
        sacrifice_a_creature,
        "Whenever a player casts a spell, sacrifice a creature.",
    )],
    ..oracle::DESECRATION_ELEMENTAL
};
