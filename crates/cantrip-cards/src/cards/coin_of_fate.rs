use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{choose, effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Which part of the cost below exiles the two cards: the {T} is part 0.
const EXILED: CostPart = CostPart(1);

/// "An opponent chooses one of the exiled cards. You put that card on the bottom of your library and return the other to the
/// battlefield tapped. You become the monarch." (CR 608.2d, 607.2a): the cards exiled to pay the cost that are still in exile. The
/// controller picks which opponent chooses. With one card left it is the one chosen, and there is no other to return.
fn an_opponent_chooses_which_returns(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let paid: Vec<ObjectId> = g.history().ability_cost_objects(item.serial, EXILED).collect();
    let cards: Vec<ObjectId> =
        paid.into_iter().flat_map(|o| g.found_all_after_move(o)).filter(|&id| g.obj(id).zone.is(ZoneKind::Exile)).collect();
    if let Some(chosen) = choose::opponent_chooses_one(g, you, item.object, Purpose::PutOnBottom, cards.clone())? {
        g.put_into_library(&[chosen], LibraryPlace::Bottom);
        for other in cards.into_iter().filter(|&card| card != chosen) {
            g.put_onto_battlefield(other, you, true)?;
        }
    }
    g.become_monarch(you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| effects::surveil(g, item, 1), "When this artifact enters, surveil 1."),
        ability(
            cost("{3}{W}, {T}").and(exile_from_graveyard_of(2, filters::creature)).and(SACRIFICE_THIS),
            an_opponent_chooses_which_returns,
            "{3}{W}, {T}, Exile two creature cards from your graveyard, Sacrifice this artifact: An opponent chooses one of the exiled cards. You put that card on the bottom of your library and return the other to the battlefield tapped. You become the monarch.",
        ),
    ],
    ..oracle::COIN_OF_FATE
};
