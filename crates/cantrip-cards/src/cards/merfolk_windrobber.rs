use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, that player mills a card" (CR 701.17a): the damaged player, the trigger's
/// subject, puts the top card of their library into their graveyard.
fn that_player_mills_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.mill(player, 1);
    }
    Ok(())
}

/// "Activate only if an opponent has eight or more cards in their graveyard" (CR 602.5): read when the ability is activated, any
/// opponent of its controller counting (CR 109.5).
fn an_opponent_has_eight_cards_in_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|opponent| q.graveyard_of(opponent).len() >= 8)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            that_player_mills_a_card,
            "Whenever this creature deals combat damage to a player, that player mills a card. (They put the top card of their library into their graveyard.)",
        ),
        ability(
            SACRIFICE_THIS,
            effects::draw_a_card,
            "Sacrifice this creature: Draw a card. Activate only if an opponent has eight or more cards in their graveyard.",
        )
        .condition(an_opponent_has_eight_cards_in_graveyard),
    ],
    ..oracle::MERFOLK_WINDROBBER
};
