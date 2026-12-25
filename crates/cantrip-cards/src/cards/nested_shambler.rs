use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, create X tapped 1/1 green Squirrel creature tokens, where X is this creature's power." X is its
/// power as it last existed on the battlefield (CR 603.10a, 608.2h), counting any counters or effects on it then.
fn create_squirrels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_equal_to_last_known_power(g, item, &tokens::SQUIRREL, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_DIES,
        create_squirrels,
        "When this creature dies, create X tapped 1/1 green Squirrel creature tokens, where X is this creature's power.",
    )],
    ..oracle::NESTED_SHAMBLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
