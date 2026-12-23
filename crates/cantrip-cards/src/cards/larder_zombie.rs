use cantrip_api::*;
use cantrip_mechanics::{effects, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// "Tap three untapped creatures you control: Surveil 1" (CR 118.3, 701.25a): the cost may tap summoning-sick creatures (CR 302.6
/// limits only {T}), this one included.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(3, untapped_creature_you_control),
        |g, item| effects::surveil(g, item, 1),
        "Tap three untapped creatures you control: Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)",
    )],
    ..oracle::LARDER_ZOMBIE
};
