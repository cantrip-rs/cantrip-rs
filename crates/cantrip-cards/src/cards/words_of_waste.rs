use cantrip_api::*;
use cantrip_mechanics::{each_discards_a_card, replacements};
use cantrip_oracle as oracle;

/// "... each opponent discards a card instead" (CR 101.4, 701.9): each opponent of the player who activated the ability, in turn order
/// from the active player, chooses a card from their hand, and those cards are discarded together. Nothing is asked of an opponent with
/// an empty hand. The draw is replaced whether or not anyone discards.
fn each_opponent_discards(g: &mut dyn Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != asker.controller).collect();
    let _ = each_discards_a_card(g, &opponents, asker.source);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        replacements::make_replacement_this_turn,
        "{1}: The next time you would draw a card this turn, each opponent discards a card instead.",
    )],
    granted_replacements: &[replacements::next_draw_this_turn_instead("instead, each opponent discards a card")
        .then(each_opponent_discards)
        .text("The next time you would draw a card this turn, each opponent discards a card instead.")],
    ..oracle::WORDS_OF_WASTE
};
