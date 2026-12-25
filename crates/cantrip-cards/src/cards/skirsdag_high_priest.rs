use cantrip_api::*;
use cantrip_mechanics::{another_untapped_creature_you_control, history, tokens};
use cantrip_oracle as oracle;

/// The two creatures tapped are others, since this one is tapped for the {T}, and may be summoning sick (CR 302.6). Morbid is part of
/// when the ability can be activated (CR 602.5): the death must come before the activation.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(tap_untapped(2, another_untapped_creature_you_control)),
        tokens::create_a_demon,
        "Morbid \u{2014} {T}, Tap two untapped creatures you control: Create a 5/5 black Demon creature token with flying. Activate only if a creature died this turn.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::SKIRSDAG_HIGH_PRIEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEMON];
