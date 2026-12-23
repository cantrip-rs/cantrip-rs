use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// The intervening "if {R} was spent to cast it" (CR 603.4): at least one red mana was spent on the spell, read from the
/// creature the ability came from, so it still answers after the creature has entered (CR 113.7a).
fn r_was_spent_to_cast_it(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).spent.get(Mana::R) >= 1
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::damage_first_target::<2>, "When this creature enters, if {R} was spent to cast it, it deals 2 damage to any target.")
        .targets(&[targets::ANY])
        .condition(r_was_spent_to_cast_it)],
    ..oracle::STEAMCORE_WEIRD
};
