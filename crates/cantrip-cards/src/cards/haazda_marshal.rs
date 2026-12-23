use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        tokens::create_a_soldier_with_lifelink,
        "Whenever this creature and at least two other creatures attack, create a 1/1 white Soldier creature token with lifelink.",
    )],
    ..oracle::HAAZDA_MARSHAL
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_LIFELINK];
