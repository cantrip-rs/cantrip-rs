use cantrip_api::*;
use cantrip_mechanics::{commander, effects, library};
use cantrip_oracle as oracle;

/// "Put all commanders you own from the command zone and from your graveyard into your hand. Then shuffle your graveyard
/// into your library." (CR 903.3, 903.9b, 701.24c): every commander card `you` own in either zone moves at once; one on the
/// battlefield or elsewhere, whoever controls it, stays. A commander's owner may send it to the command zone instead.
fn pack_up(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let commanders: Vec<ObjectId> = commander::owned_by(g.state(), you)
        .filter(|&id| matches!(g.obj(id).zone.kind(), ZoneKind::Command | ZoneKind::Graveyard))
        .collect();
    g.return_to_hand(&commanders);
    g.end_sentence();
    library::shuffle_graveyard_into_library(g, you);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(TAP), effects::gain_life_amount::<2>, "{1}, {T}: You gain 2 life."),
        ability(
            cost("{2}").and(TAP).and(EXILE_THIS),
            pack_up,
            "{2}, {T}, Exile this artifact: Put all commanders you own from the command zone and from your graveyard into your hand. Then shuffle your graveyard into your library.",
        ),
    ],
    ..oracle::CAMPFIRE
};
