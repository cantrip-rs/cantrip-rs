use cantrip_api::*;
use cantrip_mechanics::{lands, sacrifice_one_of, targets::filters};
use cantrip_oracle as oracle;

/// "If this land would enter, sacrifice a Swamp instead. If you do, put this land onto the battlefield. If you don't, put it into
/// its owner's graveyard." (CR 614.1a, 614.12a): no "may", so a player with a Swamp sacrifices one, before the land moves,
/// whatever puts it onto the battlefield (the ruling of 2004-10-04). The land itself is not there yet, so it can't be the one.
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let player = entering.controller;
    let asker = g.enters_asker(entering, player);
    let swamps = g.permanents_of(player).into_iter().filter(|&id| filters::land_type::<{ lands::sub(Subtype::Swamp) }>(&*g, &asker, id)).collect();
    if sacrifice_one_of(g, player, entering.object, 1, swamps)?.is_empty() {
        entering.instead = Some(Zone::graveyard(g.obj(entering.object).owner));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        mana_ability(TAP.and(Cost::sacrifice(1, filters::land_type::<{ lands::sub(Subtype::Swamp) }>)), add_n(Mana::B, 4), "{T}, Sacrifice a Swamp: Add {B}{B}{B}{B}."),
    ],
    ..oracle::LAKE_OF_THE_DEAD
};
