use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Plains" and "target Island" (CR 115.1, 205.3i): any permanent with the type. The land types and the colors are words of the
/// spell's text (CR 612.2).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_each_target, "Destroy target Plains and target white creature.").targets(&[
        target(targets::permanent_of_subtype::<{ sub(Subtype::Plains) }>),
        targets::creature_of_color::<{ Color::White as u8 }>(),
    ]),
    mode(effects::destroy_each_target, "Destroy target Island and target blue creature.").targets(&[
        target(targets::permanent_of_subtype::<{ sub(Subtype::Island) }>),
        targets::creature_of_color::<{ Color::Blue as u8 }>(),
    ]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::REIGN_OF_CHAOS };
