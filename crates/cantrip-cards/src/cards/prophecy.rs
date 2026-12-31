use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top card of target opponent's library. If it's a land, you gain 1 life. Then that player shuffles. Draw a card at
/// the beginning of the next turn's upkeep." (CR 701.20a, 701.24a, 603.7a): the top card is revealed to everyone, the caster gains
/// 1 only if it is a land, the target shuffles whatever the card was, and the draw is set up as this resolves. An empty library
/// reveals nothing but is still shuffled. With the target gone the spell does nothing and sets up no draw (CR 608.2b).
fn reveal_top_card_of_target_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    if let Some(&top) = top_of_library(g, opponent, 1).first() {
        g.reveal(opponent, &[top]);
        if g.chars(top).is(CardType::Land) {
            g.gain_life(item.controller, 1);
            g.end_sentence();
        }
    }
    g.shuffle(opponent);
    g.end_sentence();
    delayed::draw_at_next_turns_upkeep(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], reveal_top_card_of_target_opponent),
    delayed: &[delayed_trigger(effects::draw_a_card, "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::PROPHECY
};
