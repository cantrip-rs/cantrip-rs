use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets::filters};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "Sacrifice",
    "sacrifice an untapped Island?",
    "If you do, Soldevi Excavations enters the battlefield. If you don't, it goes into its owner's graveyard",
    "Sacrifice an Island",
    "Excavations to graveyard",
);

/// "An untapped Island you control" (CR 118.3, 608.2c): a land of the Island type, controlled by the player asked, that is untapped
/// as the cost is paid.
fn untapped_island_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.controller(id) == asker.controller && !q.obj(id).tapped && filters::land_type::<{ lands::sub(Subtype::Island) }>(q, asker, id)
}

/// "If this land would enter, sacrifice an untapped Island instead. If you do, put this land onto the battlefield. If you don't, put
/// it into its owner's graveyard." A replacement with a choice inside it (CR 614.12a), settled before the land moves, as Mox
/// Diamond's discard is. A player with no untapped Island is never asked: the sacrifice is impossible, and it goes to the graveyard.
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let player = entering.controller;
    if !g.may_pay(g.enters_asker(entering, player), entering.object, sacrifice(1, untapped_island_you_control), &ASK)? {
        entering.instead = Some(Zone::graveyard(g.obj(entering.object).owner));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    abilities: &[
        mana_ability(TAP, add_each(&[Mana::C, Mana::U]), "{T}: Add {C}{U}."),
        ability(cost("{1}, {T}"), effects::scry_one, "{1}, {T}: Scry 1."),
    ],
    ..oracle::SOLDEVI_EXCAVATIONS
};
