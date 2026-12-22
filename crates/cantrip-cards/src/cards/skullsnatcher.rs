use cantrip_api::*;
use cantrip_mechanics::{effects, ninjutsu::ninjutsu, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

/// "Target cards from that player's graveyard" (CR 115.1, 603.3d): cards of any type in the graveyard of the player the trigger is
/// about, the one dealt the combat damage.
fn card_in_that_players_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    match (t, q.event_subject()) {
        (Target::Object(id), Target::Player(p)) => targets::card_in_graveyard(q, t, &CardType::ALL) && q.obj(id).zone == Zone::graveyard(p),
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{B}"),
            "Ninjutsu {B} ({B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::exile_targets,
            "Whenever this creature deals combat damage to a player, exile up to two target cards from that player's graveyard.",
        )
        .targets(&[target(card_in_that_players_graveyard).between(0, 2)]),
    ],
    ..oracle::SKULLSNATCHER
};
