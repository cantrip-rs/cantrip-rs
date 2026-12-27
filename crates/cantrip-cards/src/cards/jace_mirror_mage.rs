use cantrip_api::*;
use cantrip_mechanics::{copy, effects, kicker, triggers};
use cantrip_oracle as oracle;

fn draw_and_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let drawn = g.draw_with_receipt(item.controller, 1);
    g.reveal(item.controller, &drawn);
    g.end_sentence();
    if let Some(&card) = drawn.first() {
        g.remove_counters(item.object, CounterKind::Loyalty, g.mana_value(card) as i32);
    }
    Ok(())
}

/// Kicker {2} (CR 702.33). The copy is of Jace, whether or not he is still there (CR 608.2h), and its two exceptions are copiable (CR
/// 707.9b); it was not kicked, so its own ability does nothing. The 0 ability reveals the card drawn and takes its mana value off Jace, or
/// all his loyalty if that is less; a draw that was replaced reveals nothing and takes off nothing (the ruling).
pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}")),
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| copy::create_token_copy_of_it(g, item, |_, copy| copy.nonlegendary().with_loyalty(1)),
            "When Jace enters, if Jace was kicked, create a token that's a copy of Jace, except it's not legendary and its starting loyalty is 1.",
        )
        .condition(kicker::was_kicked),
        ability(loyalty(1), |g, item| effects::scry(g, item, 2), "+1: Scry 2."),
        ability(loyalty(0), draw_and_reveal, "0: Draw a card and reveal it. Remove a number of loyalty counters equal to that card's mana value from Jace."),
    ],
    ..oracle::JACE_MIRROR_MAGE
};
