use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_mechanics::tokens::{self, WALL_0_3_WHITE_DEFENDER};
use cantrip_oracle as oracle;

fn create_a_wall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &WALL_0_3_WHITE_DEFENDER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    player_keywords: &[statics::YOU_HAVE_HEXPROOF],
    abilities: &[ability(loyalty(-2), create_a_wall, "\u{2212}2: Create a 0/3 white Wall creature token with defender.")],
    ..oracle::TEYO_THE_SHIELDMAGE
};

pub static EXTRA: &[&CardDef] = &[&WALL_0_3_WHITE_DEFENDER];
