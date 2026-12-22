use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put three +1/+1 counters on target creature." (CR 122.1).
pub static GIVE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::plus_one_counters_on_target::<3>),
    ..oracle::GIVE
};

/// "Remove all +1/+1 counters from target creature you control. Draw that many cards." (CR 122.1, 121.1): the number removed is
/// the number drawn; nothing if the creature is no longer a legal target as it resolves (CR 608.2b).
fn take(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let removed = g.obj(creature).counters(CounterKind::PlusOne);
    g.remove_counters(creature, CounterKind::PlusOne, removed);
    effects::draw(g, item, removed as u32)
}

pub static TAKE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], take),
    ..oracle::TAKE
};

/// "Fuse (You may cast one or both halves of this card from your hand.)" (CR 702.102).
pub static CARD: CardDef = CardDef {
    split: Some((&GIVE, &TAKE)),
    fuse: true,
    ..oracle::GIVE_TAKE
};

pub static EXTRA: &[&CardDef] = &[&GIVE, &TAKE];
