use cantrip_api::*;
use cantrip_mechanics::{library, storm};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. During your next turn, you may play that card." (CR 406, 305.1, 611.2a): not this turn, nor
/// on another player's turn before it, but only during the whole of its controller's next turn, a land under the ordinary land-play rules.
fn exile_the_top_card_to_play_during_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let grant =
        PlayGrant { lands: true, later_turns: true, when: Some(PlayCondition::DuringYourTurn), expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST };
    library::exile_top_may_play(g, you, 1, you, grant);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], exile_the_top_card_to_play_during_your_next_turn),
    abilities: &[storm::trigger("Storm (When you cast this spell, copy it for each spell cast before it this turn.)")],
    ..oracle::GALVANIC_RELAY
};
