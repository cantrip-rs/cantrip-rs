use cantrip_api::*;
use cantrip_mechanics::{choose_color, prevention, targets};
use cantrip_oracle as oracle;

const TO_CREATURE: &str = "Prevent all damage that would be dealt to another target creature this turn by sources of the color of your choice.";
const TO_PLAYER_OR_PLANESWALKER: &str = "Prevent all damage that would be dealt to target player or planeswalker this turn by sources of the color of your choice.";

/// "Prevent all damage that would be dealt to [the target] this turn by sources of the color of your choice." (CR 615.1, 608.2d): the
/// color is chosen as the ability resolves (the ruling). `first` is where the five entries with the ability's words begin.
fn protect(g: &mut dyn Game, item: &StackItem, first: u8) -> Result<(), Suspend> {
    let color = choose_color(g, item.controller, item.object)?;
    let to = g.state().target(item, 0);
    prevention::this_turn(g, item, to, first + prevention::index_of_color(color), Shield::All);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{W}"),
            |g, item| protect(g, item, 0),
            "{1}{W}: Prevent all damage that would be dealt to another target creature this turn by sources of the color of your choice.",
        )
        .targets(&[targets::OTHER_CREATURE]),
        ability(
            cost("{5}{W}{W}"),
            |g, item| protect(g, item, 5),
            "{5}{W}{W}: Prevent all damage that would be dealt to target player or planeswalker this turn by sources of the color of your choice.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    granted_preventions: &[
        prevention::from_sources_of::<0>("Prevent all damage white sources would deal to it this turn", TO_CREATURE),
        prevention::from_sources_of::<1>("Prevent all damage blue sources would deal to it this turn", TO_CREATURE),
        prevention::from_sources_of::<2>("Prevent all damage black sources would deal to it this turn", TO_CREATURE),
        prevention::from_sources_of::<3>("Prevent all damage red sources would deal to it this turn", TO_CREATURE),
        prevention::from_sources_of::<4>("Prevent all damage green sources would deal to it this turn", TO_CREATURE),
        prevention::from_sources_of::<0>("Prevent all damage white sources would deal to that player or planeswalker this turn", TO_PLAYER_OR_PLANESWALKER),
        prevention::from_sources_of::<1>("Prevent all damage blue sources would deal to that player or planeswalker this turn", TO_PLAYER_OR_PLANESWALKER),
        prevention::from_sources_of::<2>("Prevent all damage black sources would deal to that player or planeswalker this turn", TO_PLAYER_OR_PLANESWALKER),
        prevention::from_sources_of::<3>("Prevent all damage red sources would deal to that player or planeswalker this turn", TO_PLAYER_OR_PLANESWALKER),
        prevention::from_sources_of::<4>("Prevent all damage green sources would deal to that player or planeswalker this turn", TO_PLAYER_OR_PLANESWALKER),
    ],
    ..oracle::AVACYN_GUARDIAN_ANGEL
};
