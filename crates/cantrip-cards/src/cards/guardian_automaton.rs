use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "When this creature dies, you gain 3 life." (CR 119.3).
pub static CARD: CardDef = CardDef {
    abilities: &[effects::dies_gain_life::<3>( "When this creature dies, you gain 3 life.")],
    ..oracle::GUARDIAN_AUTOMATON
};
