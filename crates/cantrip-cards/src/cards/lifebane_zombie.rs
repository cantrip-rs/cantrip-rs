use cantrip_api::*;
use cantrip_mechanics::select::{self, as_many_as_can, Selection};
use cantrip_mechanics::{choose, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "A green or white creature card": the color words follow a change of the text (CR 612.2).
const GREEN_OR_WHITE_CREATURE: Selection =
    Selection::of(as_many_as_can(1), &[select::CREATURE, select::of_either_printed_color::<{ Color::Green as u8 }, { Color::White as u8 }>()]).called("green or white creature");

/// "When this creature enters, target opponent reveals their hand. You choose a green or white creature card from it and exile that
/// card." (CR 701.20a, 701.13a, 608.2d): with no such card in the hand nothing is chosen. Nothing happens if the opponent is no longer
/// a legal target (CR 608.2b).
fn reveal_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.hand_of(opponent).to_vec();
    if !hand.is_empty() {
        g.reveal(opponent, &hand);
    }
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, hand, GREEN_OR_WHITE_CREATURE)?;
    g.exile_all(&chosen);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_and_exile,
        "When this creature enters, target opponent reveals their hand. You choose a green or white creature card from it and exile that card.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::LIFEBANE_ZOMBIE
};
