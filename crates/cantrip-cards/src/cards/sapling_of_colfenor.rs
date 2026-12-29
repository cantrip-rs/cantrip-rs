use cantrip_api::*;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Reveal the top card of your library. If it's a creature card, you gain life equal to that card's toughness, lose life equal
/// to its power, then put it into your hand." (CR 701.20a, 119.3, 608.2c): three events in that order (the ruling), each
/// reading the card where it is, in the library (the ruling on a `*`), each value as its own instruction is carried out (CR
/// 608.2h): Serra Avatar's power is read after the life was gained. A noncreature card stays on top (the ruling).
fn reveal_gain_lose_and_take(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&top) = top_of_library(g, you, 1).first() else { return Ok(()) };
    g.reveal(you, &[top]);
    if !g.chars(top).is(CardType::Creature) {
        return Ok(());
    }
    let toughness = g.chars(top).toughness.map_or(0, i32::from).max(0);
    g.gain_life(you, toughness);
    g.end_sentence();
    let power = g.chars(top).power.map_or(0, i32::from).max(0);
    g.lose_life(you, power);
    g.end_sentence();
    g.return_to_hand_revealed(&[top]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        reveal_gain_lose_and_take,
        "Whenever Sapling of Colfenor attacks, reveal the top card of your library. If it's a creature card, you gain life equal to that card's toughness, lose life equal to its power, then put it into your hand.",
    )],
    ..oracle::SAPLING_OF_COLFENOR
};
