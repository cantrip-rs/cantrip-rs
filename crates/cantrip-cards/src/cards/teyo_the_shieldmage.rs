use cantrip_api::*;
use cantrip_mechanics::{statics, tokens};
use cantrip_oracle as oracle;

/// The 0/3 white Wall creature token with defender (CR 111.1, 111.4). No other card makes it yet.
pub static WALL_0_3_WHITE_DEFENDER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Defender]),
    text: "Defender",
    ..token!(Wall)
};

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
