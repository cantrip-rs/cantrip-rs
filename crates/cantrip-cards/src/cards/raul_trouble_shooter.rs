use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Once during each of your turns, you may cast a spell from among cards in your graveyard that were milled this turn" (CR
/// 601.3, 604): a permission for the card's own costs (`GrantedWay::permission`), only on Raul's controller's own turn, for a card
/// that a mill put there this turn (CR 701.17a) and that has not moved since (CR 400.7). A cast by it this turn uses it up.
fn cast_a_milled_card(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if player != asker.controller || q.state().turn.active != player || history::permission_used_this_turn(q, asker) {
        return None;
    }
    let (_, reason) = history::put_into_graveyard_this_turn(q, card)?;
    (reason == ZoneReason::Mill).then(|| Cost::mana(q.card(q.chars(card).card).cost))
}

pub static CARD: CardDef = CardDef {
    granted_ways: &[GrantedWay {
        text: "Once during each of your turns, you may cast a spell from among cards in your graveyard that were milled this turn.",
        cost: cast_a_milled_card,
        permission: true,
        ..GrantedWay::CAST
    }],
    abilities: &[ability(
        TAP,
        effects::each_player_mills::<1>,
        "{T}: Each player mills a card. (They each put the top card of their library into their graveyard.)",
    )],
    ..oracle::RAUL_TROUBLE_SHOOTER
};
