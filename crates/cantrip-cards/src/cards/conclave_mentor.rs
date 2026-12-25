use cantrip_api::*;
use cantrip_mechanics::{effects, replacements::PLUS_ONE_COUNTERS_ON_YOUR_CREATURES, triggers};
use cantrip_oracle as oracle;

/// "If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on that creature
/// instead." (CR 122.6, 614.1a) is the shared replacement Hardened Scales prints; it applies to counters put on this creature too.
/// "When this creature dies, you gain life equal to its power." (CR 119.3, 113.7a, 608.2h).
pub static CARD: CardDef = CardDef {
    replacements: &[PLUS_ONE_COUNTERS_ON_YOUR_CREATURES],
    abilities: &[triggered(triggers::THIS_DIES, effects::gain_life_equal_to_its_power, "When this creature dies, you gain life equal to its power.")],
    ..oracle::CONCLAVE_MENTOR
};
