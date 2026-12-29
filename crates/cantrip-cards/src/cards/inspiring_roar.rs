use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature you control." (CR 122.1a): an untargeted sorcery. The counters go only on the creatures its
/// controller controls when it resolves; an opposing creature is not counted.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], effects::plus_one_counter_on_each_creature_you_control),
    ..oracle::INSPIRING_ROAR
};
