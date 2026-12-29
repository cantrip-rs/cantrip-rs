use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Put two +1/+1 counters on each creature you control." (CR 122.1a): an untargeted sorcery. Only the creatures its controller
/// controls when it resolves are counted; an opposing creature is not.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::two_plus_one_counters_on_each_creature_you_control),
    ..oracle::STRENGTH_OF_THE_PACK
};
