use cantrip_api::*;
use cantrip_mechanics::{effects, mutate, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever this creature mutates, destroy target noncreature permanent. Its controller creates a 3/3 green Beast creature token"
/// (CR 701.8, 608.2h): the target's controller is read before it is destroyed, and the Beast is created whether or not the
/// permanent was destroyed; an illegal target creates nothing (CR 608.2b).
fn destroy_it_and_its_controller_creates_a_beast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_and_its_controller_creates(g, item, &tokens::BEAST_3_3)
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{G}"), "Mutate {3}{G}")],
    abilities: &[triggered(mutate::THIS_MUTATES, destroy_it_and_its_controller_creates_a_beast, "Whenever this creature mutates, destroy target noncreature permanent. Its controller creates a 3/3 green Beast creature token.")
        .targets(&[targets::NONCREATURE_PERMANENT])],
    ..oracle::SAWTUSK_DEMOLISHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];
