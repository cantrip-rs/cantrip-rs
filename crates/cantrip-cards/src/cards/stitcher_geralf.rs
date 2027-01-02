use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, tokens};
use cantrip_oracle as oracle;

/// "Each player mills three cards. Exile up to two creature cards put into graveyards this way. Create an X/X blue Zombie creature token,
/// where X is the total power of the cards exiled this way." (CR 701.17a, 608.2d, 111.1): the cards milled that did go to a graveyard,
/// whoever owns them; the power is that of the cards now in exile. With none exiled the token is 0/0; X sets its power and toughness, so a
/// total below zero is kept, not raised to 0 (CR 107.1b's exception, 111.3; owner's ruling, #3716).
fn mill_exile_and_stitch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let milled = library::each_player_mills(g, 3).cards;
    g.end_sentence();
    let creatures: Vec<ObjectId> =
        milled.into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard) && g.chars(card).is(CardType::Creature)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, creatures, select::creature_cards(select::up_to(2)))?;
    let exiled = g.exile_all(&chosen);
    let x: i32 = exiled.into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Exile)).map(|card| g.chars(card).power.unwrap_or(0)).sum();
    g.end_sentence();
    tokens::create_sized(g, item.object, you, &tokens::BLUE_ZOMBIE, (x, x), 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}, {T}"),
        mill_exile_and_stitch,
        "{2}{U}, {T}: Each player mills three cards. Exile up to two creature cards put into graveyards this way. Create an X/X blue Zombie creature token, where X is the total power of the cards exiled this way.",
    )],
    ..oracle::STITCHER_GERALF
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLUE_ZOMBIE];
