use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "target white or black creature you control": a creature you control that is white or black. Targeting follows CR 115.1.
fn white_or_black_creature_you_control_filter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_YOU_CONTROL.filter)(q, asker, t)
        && (targets::creature_of_either_color::<{ Color::White as u8 }, { Color::Black as u8 }>().filter)(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}"),
        effects::return_first_target_to_hand,
        "{2}{U}: Return target white or black creature you control to its owner's hand.",
    )
    .targets(&[target(white_or_black_creature_you_control_filter)])],
    ..oracle::ESCAPE_ROUTES
};
