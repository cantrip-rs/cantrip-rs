use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics};
use cantrip_oracle as oracle;

/// "Defending player loses 2 life" (CR 508.5, 119.3): the player the attacking creature attacked, from the attack it made. No life is
/// gained, unlike `effects::defending_player_loses_life_you_gain_life`. If that player is no longer in the game, nothing happens.
fn defending_player_loses_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    if let Some(defending) = g.defending_player(attacker) {
        g.lose_life(defending, 2);
    }
    Ok(())
}

/// Bestow {3}{B} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 (CR 613.4c). Its attack trigger is the card's own, kept by
/// the Aura.
pub static BESTOWED: CardDef = bestow::bestowed(oracle::SPITEFUL_RETURNED);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKS, bestow::this_or_enchanted_creature_attacks),
        defending_player_loses_2_life,
        "Whenever this creature or enchanted creature attacks, defending player loses 2 life.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<1, 1>,
        "Enchanted creature gets +1/+1.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{3}{B}"),
    ..oracle::SPITEFUL_RETURNED
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
