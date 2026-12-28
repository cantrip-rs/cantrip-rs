use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature or enchantment you control" (CR 115.1).
fn creature_or_enchantment_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_or_enchantment(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) == asker.controller)
}

/// Indestructible is a core keyword. "As long as your devotion to white is less than five, Heliod isn't a creature" is the
/// Gods' shared static (CR 700.5, 613.1d). "Whenever you gain life" is once for each life-gaining event (CR 603.2), and
/// "{1}{W}: Another target creature gains lifelink until end of turn" (CR 611.2a, 702.15).
pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ 1 << Color::White as u8 }, 5>(
        "As long as your devotion to white is less than five, Heliod isn't a creature.",
    )],
    abilities: &[
        triggered(
            triggers::YOU_GAIN_LIFE,
            effects::plus_one_counter_on_target,
            "Whenever you gain life, put a +1/+1 counter on target creature or enchantment you control.",
        )
        .targets(&[target(creature_or_enchantment_you_control)]),
        ability(
            cost("{1}{W}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>,
            "{1}{W}: Another target creature gains lifelink until end of turn.",
        )
        .targets(&[targets::OTHER_CREATURE]),
    ],
    ..oracle::HELIOD_SUN_CROWNED
};
