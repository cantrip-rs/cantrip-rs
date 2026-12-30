use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent mills two cards. If two nonland cards that share a color were milled this way, repeat this process" (CR 701.17a,
/// 608.2c): the target is the one chosen as the trigger went on the stack, and the repeat is the same process on the same player.
/// Two nonland cards with no color in common (a colorless one shares none, CR 105.2) do not repeat it, and a land is not counted among
/// them. However many cards a replacement effect makes the mill (CR 614.1a: The Water Crystal), any two of them may be the pair.
fn mill_two_and_repeat_if_shared_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    loop {
        let milled = g.mill_result(player, 2).milled;
        let nonland: Vec<ObjectId> = milled.into_iter().filter(|&card| !g.chars(card).is(CardType::Land)).collect();
        if g.reached_event_limit() || !library::two_milled_cards_share(&nonland, |a, b| g.chars(a).colors.intersects(g.chars(b).colors)) {
            return Ok(());
        }
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_A_CARD,
            mill_two_and_repeat_if_shared_color,
            "Whenever you draw a card, target opponent mills two cards. If two nonland cards that share a color were milled this way, repeat this process.",
        )
        .targets(&[targets::OPPONENT]),
        // "{5}{U}: Draw a card, then discard a card" (CR 602.1, 121.1, 701.9): an activated ability, usable at any time its controller has priority.
        ability(cost("{5}{U}"), effects::draw_then_discard::<1, 1>, "{5}{U}: Draw a card, then discard a card."),
    ],
    ..oracle::SPHINXS_TUTELAGE
};
