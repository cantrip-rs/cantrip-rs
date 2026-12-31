use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 1/1 green Snake creature token, a 2/2 green Wolf creature token, and a 3/3 green Elephant creature token"
/// as one instruction, so the three are created together (CR 101.4, 111.1) and a "one or more tokens enter" trigger
/// sees one event (CR 603.2c).
fn create_snake_wolf_and_elephant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_one_of_each(g, item, &[&tokens::SNAKE_1_1, &tokens::WOLF, &tokens::ELEPHANT_3_3])
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], create_snake_wolf_and_elephant),
    ..oracle::BESTIAL_MENACE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SNAKE_1_1, &tokens::WOLF, &tokens::ELEPHANT_3_3];
