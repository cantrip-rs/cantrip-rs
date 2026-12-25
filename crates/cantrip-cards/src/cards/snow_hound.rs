use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target green or blue creature you control" (CR 115.1).
fn green_or_blue_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t)
        && (targets::creature_of_either_color::<{ Color::Green as u8 }, { Color::Blue as u8 }>().filter)(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP),
        effects::return_this_and_first_target_to_hand,
        "{1}, {T}: Return this creature and target green or blue creature you control to their owner's hand.",
    )
    .targets(&[target(green_or_blue_creature_you_control)])],
    ..oracle::SNOW_HOUND
};
