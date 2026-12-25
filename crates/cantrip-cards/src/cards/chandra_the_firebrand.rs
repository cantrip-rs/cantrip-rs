use cantrip_api::*;
use cantrip_mechanics::{copy, damage_each_target, delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Chandra deals 6 damage to each of up to six targets" (CR 120.3, 608.2b): to every target still legal, all at once.
fn six_damage_to_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_target(g, item, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::damage_first_target::<1>, "+1: Chandra deals 1 damage to any target.").targets(&[targets::ANY]),
        ability(
            loyalty(-2),
            delayed::watch_for_the_next::<0>,
            "−2: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.",
        ),
        ability(loyalty(-6), six_damage_to_each, "−6: Chandra deals 6 damage to each of up to six targets.")
            .targets(&[targets::ANY.between(0, 6)]),
    ],
    delayed: &[copy::COPY_THE_NEXT_INSTANT_OR_SORCERY_YOU_CAST],
    ..oracle::CHANDRA_THE_FIREBRAND
};
