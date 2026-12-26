use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target instant or sorcery card from that player's graveyard": an instant or sorcery card in the graveyard of the player
/// combat damage was dealt to (the trigger's subject), still the card that was there (CR 115.1, 400.7, 205.2a).
/// The walk keywords come from the generated oracle (CR 702.14).
fn instant_or_sorcery_in_that_players_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    match (t, q.event_subject()) {
        (Target::Object(id), Target::Player(p)) => {
            q.obj(id).zone == Zone::graveyard(p) && targets::card_in_graveyard(q, t, &[CardType::Instant, CardType::Sorcery])
        }
        _ => false,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, effects::may_cast_first_target_free_exiling_it, "Whenever Wrexial deals combat damage to a player, you may cast target instant or sorcery card from that player's graveyard without paying its mana cost. If that spell would be put into a graveyard, exile it instead.")
        .targets(&[target(instant_or_sorcery_in_that_players_graveyard)])],
    ..oracle::WREXIAL_THE_RISEN_DEEP
};
