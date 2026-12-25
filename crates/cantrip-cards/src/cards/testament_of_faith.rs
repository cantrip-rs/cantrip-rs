use cantrip_api::*;
use cantrip_mechanics::effects::{becomes_creature_in_addition, CreatureForm};
use cantrip_oracle as oracle;

/// "This enchantment becomes an X/X Wall creature with defender in addition to its other types until end of turn" (CR 107.3a, 205.1b).
fn becomes_an_x_x_wall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x as i32;
    becomes_creature_in_addition(g, item, &CreatureForm::new(x, x, &[Subtype::Wall]).with(&[Keyword::Defender]), Duration::EndOfTurn)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}"),
        becomes_an_x_x_wall,
        "{X}: This enchantment becomes an X/X Wall creature with defender in addition to its other types until end of turn.",
    )],
    ..oracle::TESTAMENT_OF_FAITH
};
