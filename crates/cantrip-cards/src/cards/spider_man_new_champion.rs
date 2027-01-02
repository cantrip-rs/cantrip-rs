use cantrip_api::*;
use cantrip_mechanics::{damage_target, targets, triggers};
use cantrip_oracle as oracle;

/// "Spider-Man deals that much damage to any target." (CR 120.3, 603.2c): one for each card of the batch discarded.
fn deal_that_much_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.event_objects(item).len() as u32;
    damage_target(g, item, 0, cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_DISCARD,
        deal_that_much_damage,
        "Whenever you discard one or more cards, Spider-Man deals that much damage to any target.",
    )
    .once_per_batch()
    .targets(&[targets::ANY])],
    ..oracle::SPIDER_MAN_NEW_CHAMPION
};
