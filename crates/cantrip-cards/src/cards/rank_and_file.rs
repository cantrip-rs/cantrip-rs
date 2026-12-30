use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Green creatures get -1/-1 until end of turn" (CR 611.2c): the creatures that are green as the ability resolves, whoever controls them,
/// none that enter later. The color is read through the words of this creature's text (CR 612.2).
fn green_creatures_get_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    effects::pump_creatures_where(g, item.object, |q, id| q.chars(id).colors.has(green), -1, -1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        green_creatures_get_minus_one,
        "When this creature enters, green creatures get -1/-1 until end of turn.",
    )],
    ..oracle::RANK_AND_FILE
};
