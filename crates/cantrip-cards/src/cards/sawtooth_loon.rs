use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Draw two cards, then put two cards from your hand on the bottom of your library." (CR 121.1, 401.4): the controller draws
/// two, then chooses two cards of the hand (fewer if the hand has fewer) to put on the bottom, in the order chosen.
fn draw_two_then_put_two_on_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let chosen = choose::select(
        g, item.controller, item.object, Purpose::PutOnBottom, hand,
        select::cards(select::as_many_as_can(2)),
    )?;
    g.put_into_library(&chosen, LibraryPlace::Bottom);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_a_creature_of_either_color_you_control::<{ Color::White as u8 }, { Color::Blue as u8 }>,
            "When this creature enters, return a white or blue creature you control to its owner's hand.",
        ),
        triggered(
            THIS_ENTERS,
            draw_two_then_put_two_on_bottom,
            "When this creature enters, draw two cards, then put two cards from your hand on the bottom of your library.",
        ),
    ],
    ..oracle::SAWTOOTH_LOON
};
