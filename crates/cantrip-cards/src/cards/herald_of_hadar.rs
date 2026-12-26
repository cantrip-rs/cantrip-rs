use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Roll a d20. 1—9 | Each opponent loses 2 life. 10—19 | Each opponent loses 2 life and you gain 2 life. 20 | Each opponent loses 2
/// life and you gain 2 life. Create two Treasure tokens" (CR 706.3, 119.3, 111.10a).
fn circle_of_death(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.roll_die(item.controller, 20).result {
        1..=9 => effects::each_opponent_loses_2_life(g, item),
        10..=19 => effects::each_opponent_loses_life_you_gain_life::<2>(g, item),
        20 => {
            effects::each_opponent_loses_life_you_gain_life::<2>(g, item)?;
            tokens::create_by_rule(g, item.controller, &tokens::TREASURE, 2, false).map(drop)
        }
        _ => Ok(()),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{B}"),
        circle_of_death,
        "Circle of Death \u{2014} {5}{B}: Roll a d20. 1\u{2014}9 | Each opponent loses 2 life. 10\u{2014}19 | Each opponent loses 2 life and you gain 2 life. 20 | Each opponent loses 2 life and you gain 2 life. Create two Treasure tokens.",
    )],
    ..oracle::HERALD_OF_HADAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
