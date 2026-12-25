use cantrip_api::*;
use cantrip_mechanics::{redirection, targets};
use cantrip_oracle as oracle;

/// The next X damage to the target is dealt to Hazduhr (CR 107.3a, 614.9).
fn take_the_next_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    redirection::next_damage_to_first_target_is_dealt_to_this(g, item, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}").and(TAP), take_the_next_x,
        "{X}, {T}: The next X damage that would be dealt this turn to target white creature you control is dealt to Hazduhr instead.")
        .targets(&[targets::creature_of_color_you_control::<{ Color::White as u8 }>()])],
    granted_replacements: &[redirection::next_damage(redirection::to_whom_it_names,
        "The next X damage that would be dealt this turn to target white creature you control is dealt to Hazduhr instead.")],
    ..oracle::HAZDUHR_THE_ABBOT
};
