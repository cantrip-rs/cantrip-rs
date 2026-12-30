use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{R}: Target creature gains haste until end of turn." (CR 702.10b, 611.2a) and "{1}{W}: Target creature gains first strike
/// until end of turn." (CR 702.7b): two targeted activations on any creature, each granting one keyword to the chosen creature.
fn target_creature_gains_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}"), target_creature_gains_haste, "{1}{R}: Target creature gains haste until end of turn.")
            .targets(&[targets::CREATURE]),
        ability(cost("{1}{W}"), effects::first_target_gains_first_strike, "{1}{W}: Target creature gains first strike until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::BOROS_GUILDMAGE
};
