use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "{3}, {T}: Target player puts the bottom card of their library into their graveyard. If it's a creature card, you create a 2/2
/// black Zombie creature token." The bottom card is the last card of the library's order; an empty library has none, so nothing
/// moves. Whether it is a creature is read off the card before it moves.
fn put_bottom_card_into_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let Some(&bottom) = g.state().zone(Zone::library(player)).last() else { return Ok(()) };
    let creature = g.chars(bottom).is(CardType::Creature);
    g.put_into_graveyard(&[bottom]);
    if creature {
        tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}, {T}"),
        put_bottom_card_into_graveyard,
        "{3}, {T}: Target player puts the bottom card of their library into their graveyard. If it's a creature card, you create a 2/2 black Zombie creature token.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::CELLAR_DOOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
