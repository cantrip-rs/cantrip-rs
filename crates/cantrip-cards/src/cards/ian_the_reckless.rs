use cantrip_api::*;
use cantrip_mechanics::modified::is_or_was_modified;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const DEAL_DAMAGE: Question = Question::new(
    "DealDamage",
    "have Ian the Reckless deal damage equal to its power to you and the chosen target?",
    "Otherwise it deals no damage",
    "Deal the damage",
    "Don't deal damage",
);

/// "if it's modified" (CR 603.4, 700.9): a counter on Ian, or an Equipment or an Aura its controller controls attached to him. Asked
/// as the attack trigger goes on the stack and again as it resolves, then as he last was if he has left (CR 608.2h).
fn ian_is_modified(q: &dyn Query, asker: &Asker) -> bool {
    is_or_was_modified(q, asker.source)
}

/// "You may have it deal damage equal to its power to you and any target" (CR 120.3, 120.2): the controller decides as it resolves;
/// Ian's power is read then, or as it last was if he has left (CR 608.2h, 113.7a). The target and you are dealt that damage together,
/// one event. A target that is no longer legal leaves the ability with no legal target, so it does not resolve at all (CR 608.2b).
fn ian_deals_its_power_to_you_and_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DEAL_DAMAGE))? {
        return Ok(());
    }
    let power = targets::power_or_last_known(g, item.object).max(0) as u32;
    let target = g.state().target(item, 0);
    g.damage_together(&[(item.object, target, power), (item.object, Target::Player(item.controller), power)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        ian_deals_its_power_to_you_and_the_target,
        "Whenever Ian the Reckless attacks, if it's modified, you may have it deal damage equal to its power to you and any target. (Equipment, Auras you control, and counters are modifications.)",
    )
    .targets(&[targets::ANY])
    .condition(ian_is_modified)],
    ..oracle::IAN_THE_RECKLESS
};
