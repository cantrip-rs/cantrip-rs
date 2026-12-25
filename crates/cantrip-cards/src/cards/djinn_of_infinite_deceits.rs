use cantrip_api::*;
use cantrip_mechanics::{combat, exchange, targets};
use cantrip_oracle as oracle;

/// "You can't activate this ability during combat."
fn not_during_combat(q: &dyn Query, _: &Asker) -> bool {
    !combat::during_combat(q)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, exchange::control_of_two_targets, "{T}: Exchange control of two target nonlegendary creatures. You can't activate this ability during combat.")
        .targets(&[targets::NONLEGENDARY_CREATURE.between(2, 2)])
        .condition(not_during_combat)],
    ..oracle::DJINN_OF_INFINITE_DECEITS
};
