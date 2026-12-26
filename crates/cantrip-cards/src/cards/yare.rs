use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature defending player controls gets +3/+0 until end of turn. That creature can block up to two additional creatures this
/// turn." (CR 611.2a, 509.1a): the second sentence is a rule about the creature, not an ability it gains.
fn pump_and_block_two_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<3, 0>(g, item)?;
    g.end_sentence();
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::BlockCapacity(BlockCapacity::Additional(2)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::spell_creature_defending_player_controls)], pump_and_block_two_more),
    ..oracle::YARE
};
