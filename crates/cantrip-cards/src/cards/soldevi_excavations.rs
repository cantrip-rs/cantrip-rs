use cantrip_api::*;
use cantrip_mechanics::{effects, lands, sacrifice_one_of, targets::filters};
use cantrip_oracle as oracle;

/// "If this land would enter, sacrifice an untapped Island instead. If you do, put this land onto the battlefield. If you don't, put
/// it into its owner's graveyard." The sacrifice is an instruction, with no "may" (Mox Diamond has one): a player with an untapped
/// Island must sacrifice one, choosing only which (CR 614.6, 701.21a), before the land moves (CR 614.12a). "If you don't" is a player
/// with none they can sacrifice, the impossible instruction being ignored (CR 101.3). An Island is a land of that type, the word read
/// through this land's text (CR 612.2).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let player = entering.controller;
    let asker = g.enters_asker(entering, player);
    let untapped_islands = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| !g.obj(id).tapped && filters::land_type::<{ lands::sub(Subtype::Island) }>(&*g, &asker, id))
        .collect();
    if sacrifice_one_of(g, player, entering.object, 1, untapped_islands)?.is_empty() {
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
