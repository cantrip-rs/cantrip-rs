use cantrip_api::*;
use cantrip_mechanics::{mutate, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{3}{G/U}{G/U}"), "Mutate {3}{G/U}{G/U}")],
    abilities: &[triggered(mutate::THIS_MUTATES, tokens::create_a_3_3_beast, "Whenever this creature mutates, create a 3/3 green Beast creature token.")],
    ..oracle::TRUMPETING_GNARR
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];
