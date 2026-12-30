use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// "Target creature gets +1/+1 until end of turn. Then if that creature has power 4 or greater, it gains first strike until end
/// of turn." (CR 611.2a, 608.2c, 613.1f): the second sentence is read after the pump, so the power is the pumped power (CR
/// 608.2c). Nothing happens if the target is no longer legal (CR 608.2b).
fn pump_then_first_strike_if_power_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_then_gains_if(
        g,
        item,
        (1, 1),
        |q, creature| q.chars(creature).power.is_some_and(|power| power >= 4),
        &[Keyword::FirstStrike],
    )
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(LANDFALL, pump_then_first_strike_if_power_four, "Landfall \u{2014} Whenever a land you control enters, target creature gets +1/+1 until end of turn. Then if that creature has power 4 or greater, it gains first strike until end of turn.")
        .targets(&[targets::CREATURE])],
    ..oracle::STRIDER_RANGER_OF_THE_NORTH
};
