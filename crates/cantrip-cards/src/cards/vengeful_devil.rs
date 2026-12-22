use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Morbid — {T}: This creature deals 1 damage to any target. Activate only if a creature died this turn." The activation
/// restriction is checked as the ability is activated (CR 602.5b), tokens included; the {T} cost is paid as a cost (CR 602.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::damage_first_target::<1>, "Morbid — {T}: This creature deals 1 damage to any target. Activate only if a creature died this turn.")
        .targets(&[targets::ANY])
        .condition(history::a_creature_died_this_turn)],
    ..oracle::VENGEFUL_DEVIL
};
