use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu::ninjutsu, targets, triggers};
use cantrip_oracle as oracle;

/// "Target nonblack creature that player controls" (CR 115.1, 603.3d): a creature of the player the trigger is about, the one dealt
/// the combat damage; a colorless creature is nonblack (CR 105.2).
fn nonblack_creature_that_player_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_that_player_controls(q, asker, t) && (targets::NONBLACK_CREATURE.filter)(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{2}{B}"),
            "Ninjutsu {2}{B} ({2}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::destroy_first_target,
            "Whenever this creature deals combat damage to a player, destroy target nonblack creature that player controls.",
        )
        .targets(&[target(nonblack_creature_that_player_controls)]),
    ],
    ..oracle::THROAT_SLITTER
};
