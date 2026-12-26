use cantrip_api::*;
use cantrip_mechanics::{devoid, library, triggers};
use cantrip_oracle as oracle;

/// "Exile all cards from your library face down, then shuffle all cards from your graveyard into your library" (CR 406.3, 701.24): the
/// cards exiled go together and no player may look at them (the ruling).
fn turn_the_library_over(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.state().zone(Zone::library(item.controller)).to_vec();
    g.exile_face_down(&cards, None);
    library::shuffle_graveyard_into_library(g, item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        turn_the_library_over,
        "When this creature enters, exile all cards from your library face down, then shuffle all cards from your graveyard into your library.",
    )],
    ..oracle::INVERTER_OF_TRUTH
};
