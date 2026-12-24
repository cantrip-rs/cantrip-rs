use cantrip_api::*;
use cantrip_mechanics::{sacrifice_chosen, tokens};
use cantrip_oracle as oracle;

/// "{1}{U}, {T}: Create a 2/2 blue Homunculus creature token, then sacrifice a creature." (CR 111.1, 701.21a): the token is made
/// first, and its controller then sacrifices a creature of their choice, which may be the token or this creature itself.
fn create_a_homunculus_then_sacrifice_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    tokens::create(g, player, &tokens::HOMUNCULUS_2_2_BLUE, 1)?;
    sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature)).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}").and(TAP),
        create_a_homunculus_then_sacrifice_a_creature,
        "{1}{U}, {T}: Create a 2/2 blue Homunculus creature token, then sacrifice a creature.",
    )],
    ..oracle::STITCHERS_APPRENTICE
};

pub static EXTRA: &[&CardDef] = &[&tokens::HOMUNCULUS_2_2_BLUE];
