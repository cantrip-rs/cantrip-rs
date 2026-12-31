use cantrip_api::*;
use cantrip_mechanics::{
    attach::{attached_to_it, tap_attached},
    targets,
    triggers::THIS_ENTERS,
};
use cantrip_oracle as oracle;

/// "Tap enchanted creature. It deals damage to you equal to its power." (CR 608.2h): the creature the Aura is attached to
/// as this resolves, or was last attached to if the Aura is gone (the 2021-02-05 rulings), and its power then or as it
/// last existed. The creature is the source of the damage.
fn tap_it_and_it_damages_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = tap_attached(g, item) else { return Ok(()) };
    g.end_sentence();
    let power = targets::power_or_last_known(g, creature).max(0) as u32;
    g.damage(creature, Target::Player(item.controller), power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, tap_it_and_it_damages_you, "When this Aura enters, tap enchanted creature. It deals damage to you equal to its power.")],
    untap_bans: &[attached_to_it],
    ..oracle::BIND_THE_MONSTER
};
