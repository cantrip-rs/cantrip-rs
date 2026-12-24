use cantrip_api::*;
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ATTACKS;
use cantrip_oracle as oracle;

/// "Defending player loses 1 life and you gain 1 life" (CR 508.5, 119.3), for the creature that attacked: the trigger is about
/// that creature (`Fired::about`), so the defending player is the player it attacked, or the controller of the planeswalker or the
/// protector of the battle it attacked (`Query::defending_player`). One trigger per attacking creature.
fn defending_player_of_attacker_loses_1_you_gain_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    if let Some(defending) = g.defending_player(attacker) {
        g.lose_life(defending, 1);
    }
    g.gain_life(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_ATTACKS,
        defending_player_of_attacker_loses_1_you_gain_1,
        "Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life.",
    )],
    ..oracle::CAMPAIGN_OF_VENGEANCE
};
