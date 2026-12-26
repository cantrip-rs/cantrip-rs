use cantrip_api::*;
use cantrip_mechanics::{library, ravenous, select};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Spore Chimney \u{2014} When this creature enters, search your library for up to X basic land cards, put them onto the battlefield
/// tapped, then shuffle." X is the creature's own X (CR 107.3m), read as the ability resolves.
fn spore_chimney(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(g.obj(item.object).x);
    library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(x)), true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(ravenous::enters),
    abilities: &[
        ravenous::draw_trigger("When Sporocyst enters, if X is 5 or more, draw a card."),
        triggered(THIS_ENTERS, spore_chimney, "Spore Chimney \u{2014} When this creature enters, search your library for up to X basic land cards, put them onto the battlefield tapped, then shuffle."),
    ],
    ..oracle::SPOROCYST
};
