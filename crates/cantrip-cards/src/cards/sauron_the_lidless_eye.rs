use cantrip_api::*;
use cantrip_mechanics::{effects, effects::gain_control_untap_haste, targets, triggers};
use cantrip_oracle as oracle;

/// "When Sauron enters, gain control of target creature an opponent controls until end of turn. Untap it. It gains haste until end
/// of turn." (CR 613.1b, 611.2, 702.10): the creature is taken as the ability resolves, and nothing if the target is no longer legal
/// (CR 608.2b).
fn threaten_target_opponent_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_control_untap_haste(g, item);
    Ok(())
}

/// "{1}{B}{R}: Creatures you control get +2/+0 until end of turn. Each opponent loses 2 life." (CR 611.2c, 608.2c): the pump is
/// done first, then each opponent loses 2 life, as the two sentences are followed in order.
fn pump_and_each_opponent_loses_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_get::<2, 0>(g, item)?;
    effects::each_opponent_loses_2_life(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, threaten_target_opponent_creature, "When Sauron enters, gain control of target creature an opponent controls until end of turn. Untap it. It gains haste until end of turn.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        ability(cost("{1}{B}{R}"), pump_and_each_opponent_loses_2, "{1}{B}{R}: Creatures you control get +2/+0 until end of turn. Each opponent loses 2 life."),
    ],
    ..oracle::SAURON_THE_LIDLESS_EYE
};
