use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

/// "You mill that many cards. You may put a Saga card and/or a land card from among them onto the battlefield." (CR 701.17c,
/// 608.2d): up to one of each among the cards this mill moved, wherever they went, both chosen before either moves and entering
/// together. A card that is both (Urza's Saga) fills either place but not both.
fn mill_and_put_a_saga_and_or_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let milled = g.mill(you, item.matched_damage_amount());
    g.end_sentence();
    let saga = select::cards(select::up_to(1)).with(select::subtype_card(Subtype::Saga)).called("Saga");
    let land = select::land_cards(select::up_to(1));
    let chosen = choose::a_card_and_or_a_card(g, you, item.object, Purpose::PutOntoBattlefield, milled, saga, land)?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        mill_and_put_a_saga_and_or_a_land,
        "Whenever Eivor deals combat damage to a player, you mill that many cards. You may put a Saga card and/or a land card from among them onto the battlefield.",
    )
    .damage_amount()],
    ..oracle::EIVOR_WOLF_KISSED
};
