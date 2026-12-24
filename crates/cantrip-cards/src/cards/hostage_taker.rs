use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Exile another target creature or artifact until this creature leaves the battlefield" (CR 610.3). The card exiled is the
/// object it became in exile, which is the one the permission is given to (CR 400.7). If this creature already left, nothing is
/// exiled (CR 610.3b), so no permission is given. "You may cast that card for as long as it remains exiled, and mana of any
/// type can be spent to cast that spell."
fn exile_until_leaves_and_you_may_cast_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    for card in g.exile_with(&[target], g.linked(item), true) {
        g.allow_play(card, item.controller, PlayGrant { any_type: true, ..PlayGrant::CAST });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_until_leaves_and_you_may_cast_it,
        "When this creature enters, exile another target creature or artifact until this creature leaves the battlefield. You may cast that card for as long as it remains exiled, and mana of any type can be spent to cast that spell.",
    )
    .targets(&[targets::ANOTHER_CREATURE_OR_ARTIFACT])],
    ..oracle::HOSTAGE_TAKER
};
