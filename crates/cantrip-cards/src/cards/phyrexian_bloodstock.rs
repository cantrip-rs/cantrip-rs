use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature leaves the battlefield, destroy target white creature. It can't be regenerated" (CR 603.10a, 701.8, 701.19c):
/// any way of leaving the battlefield triggers it; the target is a white creature of any controller, chosen on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_LEAVES,
        effects::destroy_first_target_no_regen,
        "When this creature leaves the battlefield, destroy target white creature. It can't be regenerated.",
    )
    .targets(&[targets::creature_of_color::<{ Color::White as u8 }>()])],
    ..oracle::PHYREXIAN_BLOODSTOCK
};
