use cantrip_api::*;
use cantrip_mechanics::hand;
use cantrip_oracle as oracle;

/// "Return this card from your graveyard to the battlefield tapped and attacking" (CR 508.4): the card returns as a new object,
/// attacking what its controller chooses; nothing returns once it is no longer the object the ability came from (CR 400.7).
fn return_tapped_and_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if is_live(g, item.object) {
        hand::put_tapped_and_attacking(g, item.object, item.controller, item.object)?;
    }
    Ok(())
}

/// "Activate only during the declare attackers step and only if you're attacking two or more opponents." (CR 602.5, 508.1b): the
/// players your creatures are attacking as you activate it. A creature attacking a planeswalker or a battle attacks no player, and one
/// that has left combat attacks nobody.
fn declare_attackers_step_and_attacking_two_or_more_opponents(q: &dyn Query, asker: &Asker) -> bool {
    let state = q.state();
    if state.turn.step() != Step::DeclareAttackers {
        return false;
    }
    let attacked: Vec<Target> = state
        .attackers
        .iter()
        .filter(|a| q.controller(a.id) == asker.controller && matches!(a.target, Target::Player(_)))
        .map(|a| a.target)
        .collect();
    attacked.iter().any(|&t| t != attacked[0])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}"),
        return_tapped_and_attacking,
        "{2}{R}: Return this card from your graveyard to the battlefield tapped and attacking. Activate only during the declare attackers step and only if you're attacking two or more opponents.",
    )
    .condition(declare_attackers_step_and_attacking_two_or_more_opponents)
    .from(ZoneKind::Graveyard)],
    ..oracle::NEMESIS_PHOENIX
};
