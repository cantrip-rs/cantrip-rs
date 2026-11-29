use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1 counters are put on that
/// creature instead." (CR 614.1a, 122.6): a creature entering under you with counters too (the ruling); two of it make
/// four times as many, each applied once (CR 614.5), in the order the creature's controller chooses (CR 616.1).
pub static CARD: CardDef =
    CardDef { replacements: &[replacements::DOUBLE_PLUS_ONE_COUNTERS_ON_YOUR_CREATURES], ..oracle::BRANCHING_EVOLUTION };
