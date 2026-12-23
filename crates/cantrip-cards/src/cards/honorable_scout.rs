use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you gain 2 life for each black and/or red creature target opponent controls." (CR 119.3, 608.2c):
/// the target is the opponent chosen as the trigger goes on the stack; their creatures are counted as it resolves. A creature that is
/// both black and red counts once. The color words are read through this card's text (CR 612.2).
fn gain_2_life_for_each_black_or_red_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = item.target(0).player() else { return Ok(()) };
    let words = g.words(item.object);
    let (black, red) = (words.color(Color::Black), words.color(Color::Red));
    let creatures = g
        .permanents_of(opponent)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && (chars.colors.has(black) || chars.colors.has(red))
        })
        .count() as i32;
    effects::gain_life(g, item, 2 * creatures)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_2_life_for_each_black_or_red_creature,
        "When this creature enters, you gain 2 life for each black and/or red creature target opponent controls.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::HONORABLE_SCOUT
};
