use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Deals 2 damage to target creature. When that creature dies this turn, ..." (CR 603.7a-c): the delayed ability watches
/// that creature however it comes to die, whether or not the damage was dealt.
fn burn_and_watch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<2>(g, item)?;
    delayed::this_turn_watching_target_0(g, item)
}

/// "Deals 3 damage to the creature's controller" (CR 608.2h): who controlled it as it last existed.
fn burn_its_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let controller = g.controller(creature);
    g.damage(item.object, Target::Player(controller), 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], burn_and_watch),
    delayed: &[triggered(triggers::THIS_DIES, burn_its_controller, "When that creature dies this turn, Searing Blood deals 3 damage to the creature's controller.")],
    ..oracle::SEARING_BLOOD
};
