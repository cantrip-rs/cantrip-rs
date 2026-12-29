use cantrip_api::*;
use cantrip_mechanics::replacements::{exile_if_it_would_die, CREATURE_EXILED_INSTEAD_OF_DYING};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Burn the Accursed deals 5 damage to target creature and 2 damage to that creature's controller. If that creature would die
/// this turn, exile it instead." (CR 120.3, 614.1a): both amounts are one event. The last sentence is about the target, dealt damage
/// or not.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(creature);
    g.damage_together(&[(item.object, Target::Object(creature), 5), (item.object, Target::Player(controller), 2)]);
    g.end_sentence();
    exile_if_it_would_die(g, item, 0, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    granted_replacements: &[CREATURE_EXILED_INSTEAD_OF_DYING.text("If that creature would die this turn, exile it instead.")],
    ..oracle::BURN_THE_ACCURSED
};
