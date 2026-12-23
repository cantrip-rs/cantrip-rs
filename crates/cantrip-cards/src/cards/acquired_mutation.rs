use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Defending player gets two rad counters" (CR 122.1i) for "Whenever enchanted creature attacks" (CR 508.1a): the subject is
/// the attacking creature, and the defending player is the one it attacks (CR 508.5), so the attack's defender gets the counters.
fn defending_player_gets_two_rad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    if let Some(defending) = g.defending_player(attacker) {
        g.give_rad(defending, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT,
        defending_player_gets_two_rad,
        "Whenever enchanted creature attacks, defending player gets two rad counters.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<2, 2>,
        "Enchanted creature gets +2/+2.",
    )],
    goads: &[attach::attached_to_it],
    ..oracle::ACQUIRED_MUTATION
};
