use cantrip_api::*;
use cantrip_mechanics::{choose_color, flashback, prevention, untapped_white_creature_you_control};
use cantrip_oracle as oracle;

const TEXT: &str = "Prevent all damage that sources of the color of your choice would deal this turn.";

/// The color is chosen as this resolves (CR 608.2d).
fn prevent_damage_from_a_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = choose_color(g, item.controller, item.object)?;
    prevention::this_turn(g, item, Target::None, prevention::index_of_color(chosen), Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_damage_from_a_color),
    ways: &[flashback::way(tap_untapped(1, untapped_white_creature_you_control), "Flashback\u{2014}Tap an untapped white creature you control. (You may cast this card from your graveyard for its flashback cost. Then exile it.)")],
    granted_preventions: &[
        prevention::from_sources_of::<0>("Prevent all damage white sources would deal this turn", TEXT),
        prevention::from_sources_of::<1>("Prevent all damage blue sources would deal this turn", TEXT),
        prevention::from_sources_of::<2>("Prevent all damage black sources would deal this turn", TEXT),
        prevention::from_sources_of::<3>("Prevent all damage red sources would deal this turn", TEXT),
        prevention::from_sources_of::<4>("Prevent all damage green sources would deal this turn", TEXT),
    ],
    ..oracle::PRISMATIC_STRANDS
};
