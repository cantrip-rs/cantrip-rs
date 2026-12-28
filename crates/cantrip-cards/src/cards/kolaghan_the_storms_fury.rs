use cantrip_api::*;
use cantrip_mechanics::{dash, effects, lands, triggers};
use cantrip_oracle as oracle;

/// Flying is a core keyword. "Whenever a Dragon you control attacks, creatures you control get +1/+0 until end of turn"
/// (CR 508.3a, 611.2c): once for each attacking Dragon, this one too, for the creatures you control as it resolves.
pub static CARD: CardDef = CardDef {
    statics: &[dash::HASTE],
    ways: &[dash::way(mana("{3}{B}{R}"), "Dash {3}{B}{R}")],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Dragon) }>),
        effects::creatures_you_control_get::<1, 0>,
        "Whenever a Dragon you control attacks, creatures you control get +1/+0 until end of turn.",
    )],
    ..oracle::KOLAGHAN_THE_STORMS_FURY
};
