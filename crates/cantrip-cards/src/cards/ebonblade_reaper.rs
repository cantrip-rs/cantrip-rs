use cantrip_api::*;
use cantrip_mechanics::{effects, morph, triggers};
use cantrip_oracle as oracle;

/// "You lose half your life, rounded up" (CR 119.3): the controller loses half their life, rounded up, on each attack.
/// The combat-damage half makes the damaged player lose half theirs. Morph {3}{B}{B} (CR 702.37a).
fn you_lose_half_your_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::lose_half_their_life(g, item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{B}{B}")), "Morph {3}{B}{B}")],
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            you_lose_half_your_life,
            "Whenever this creature attacks, you lose half your life, rounded up.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::subject_player_loses_half_their_life,
            "Whenever this creature deals combat damage to a player, that player loses half their life, rounded up.",
        ),
    ],
    ..oracle::EBONBLADE_REAPER
};
