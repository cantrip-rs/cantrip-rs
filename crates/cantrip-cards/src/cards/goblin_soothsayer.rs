use cantrip_api::*;
use cantrip_mechanics::{behold, effects};
use cantrip_oracle as oracle;

/// "Red creatures get +1/+1 until end of turn" (CR 611.2c): the creatures that are red as the ability resolves, whoever controls them, none
/// that enter later. The color is read through the words of this creature's text (CR 612.2).
fn red_creatures_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let red = g.words(item.object).color(Color::Red);
    effects::pump_creatures_where(g, item.object, |q, id| q.chars(id).colors.has(red), 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}").and(TAP).and(sacrifice(1, behold::goblin)),
        red_creatures_get_plus_one,
        "{R}, {T}, Sacrifice a Goblin: Red creatures get +1/+1 until end of turn.",
    )],
    ..oracle::GOBLIN_SOOTHSAYER
};
