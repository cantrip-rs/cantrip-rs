use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When a creature you control dies, sacrifice this enchantment. If you do, create four 1/1 colorless Spirit creature tokens."
/// (CR 603.2, 701.21, 111.4). Each creature that dies is its own trigger (2018-03-16 ruling), so two creatures dying together
/// trigger twice. The sacrifice names this enchantment as it is on the battlefield now: once a first trigger has sacrificed it, a
/// second trigger finds nothing to sacrifice, and makes no tokens, because "if you do" is then false.
fn sacrifice_this_for_four_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.sacrifice(you, &[item.object]).is_empty() {
        return Ok(());
    }
    tokens::create(g, you, &tokens::SPIRIT_1_1_COLORLESS, 4)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_DIES,
        sacrifice_this_for_four_spirits,
        "When a creature you control dies, sacrifice this enchantment. If you do, create four 1/1 colorless Spirit creature tokens.",
    )],
    ..oracle::PROMISE_OF_BUNREI
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
