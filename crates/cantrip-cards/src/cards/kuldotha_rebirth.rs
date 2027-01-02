use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice an artifact. Create three 1/1 red Goblin creature tokens."
/// (CR 118.8, 111.1)
pub static CARD: CardDef = CardDef {
    additional_cost: Some(Cost::sacrifice(1, targets::filters::artifact)),
    spell: spell(&[], tokens::create_goblins::<3>),
    ..oracle::KULDOTHA_REBIRTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
