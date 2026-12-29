use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, draw a card for each Shrine you control." (CR 503.1, 603.2, 121.1): the Shrines are counted as the
/// trigger resolves, any permanent the controller controls with the Shrine subtype, read through the Honden's own text (CR 612.2).
fn draw_a_card_per_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let shrine = g.words(item.object).subtype(Subtype::Shrine);
    let shrines = permanents_with_subtype_you_control(g, item.controller, shrine);
    g.draw(item.controller, shrines as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        draw_a_card_per_shrine,
        "At the beginning of your upkeep, draw a card for each Shrine you control.",
    )],
    ..oracle::HONDEN_OF_SEEING_WINDS
};
