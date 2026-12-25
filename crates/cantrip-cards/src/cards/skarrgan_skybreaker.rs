use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::bloodthirst, effects, targets};
use cantrip_oracle as oracle;

/// "{1}, Sacrifice this creature: It deals damage equal to its power to any target" (CR 701.21a, 120.3): the power it had as the
/// ability resolves, or as it last was on the battlefield (CR 608.2h); a power of 0 or less deals none (CR 107.1b).
const BLAST: AbilityDef =
    ability(cost("{1}").and(SACRIFICE_THIS), effects::this_deals_damage_equal_to_its_power_to_first_target, "{1}, Sacrifice this creature: It deals damage equal to its power to any target.")
        .targets(&[targets::ANY]);

pub static CARD: CardDef = CardDef { abilities: &[bloodthirst::<3>(), BLAST], ..oracle::SKARRGAN_SKYBREAKER };
