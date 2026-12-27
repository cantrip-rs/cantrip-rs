use cantrip_api::*;
use cantrip_mechanics::{choose, copy, select, triggers};
use cantrip_oracle as oracle;

/// "You may exile a creature card from your graveyard. If you do, create a token that's a copy of that card, except it's a 4/4 black
/// Zombie. It gains haste until end of turn." (CR 608.2d, 707.9b, 611.2a): nothing is targeted, and the haste is no part of the token's
/// copiable values.
fn exile_for_a_zombie_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let graveyard = g.state().graveyard_cards(you).collect::<Vec<_>>();
    let Some(&card) = choose::select(g, you, item.object, Purpose::Exile, graveyard, select::CREATURE_CARD)?.first() else { return Ok(()) };
    let values = copy::copy_except_its_a(g, item.object, card, Subtype::Zombie, ColorSet::of(Color::Black), 4, 4);
    g.exile_all(&[card]);
    copy::create_token_copy_with_haste(g, item, values, Duration::EndOfTurn)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        exile_for_a_zombie_copy,
        "At the beginning of combat on your turn, you may exile a creature card from your graveyard. If you do, create a token that's a copy of that card, except it's a 4/4 black Zombie. It gains haste until end of turn.",
    )],
    ..oracle::GOD_PHARAOHS_GIFT
};
