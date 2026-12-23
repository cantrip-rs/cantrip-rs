use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 1 life for each black and/or red permanent target opponent controls." (CR 119.3, 608.2c):
/// the target is the opponent chosen as the trigger goes on the stack; their permanents are counted as it resolves. A permanent
/// that is both black and red counts once. The color words are read through this card's text (CR 612.2).
fn gain_1_life_for_each_black_or_red_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.target(0).player() else { return Ok(()) };
    let words = g.words(item.object);
    let (black, red) = (words.color(Color::Black), words.color(Color::Red));
    let permanents = g
        .permanents_of(opponent)
        .into_iter()
        .filter(|&id| {
            let colors = g.chars(id).colors;
            colors.has(black) || colors.has(red)
        })
        .count() as i32;
    effects::gain_life(g, item, permanents)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_1_life_for_each_black_or_red_permanent,
        "When this creature enters, you gain 1 life for each black and/or red permanent target opponent controls.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::KITHKIN_ZEALOT
};
