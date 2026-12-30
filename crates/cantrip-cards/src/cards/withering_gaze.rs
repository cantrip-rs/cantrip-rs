use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You draw a card for each Forest and green card in it." (CR 701.20a, 121.1): the hand is
/// revealed, then one card is drawn for each card in it that is a Forest or green (CR 105.2, 205.3i), each card counted once. A
/// target that is no longer legal leaves the spell with nothing to do (CR 608.2b). "Forest" and "green" are read through the
/// spell's own text (CR 612.2).
fn target_opponent_reveals_hand_and_you_draw_per_forest_or_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.hand_of(player).to_vec();
    g.reveal(player, &hand);
    g.end_sentence();
    let forest = g.words(item.object).subtype(Subtype::Forest);
    let green = g.words(item.object).color(Color::Green);
    let count = hand.iter().filter(|&&card| g.chars(card).has_subtype(forest) || g.chars(card).colors.has(green)).count();
    g.draw(item.controller, count as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], target_opponent_reveals_hand_and_you_draw_per_forest_or_green), ..oracle::WITHERING_GAZE };
