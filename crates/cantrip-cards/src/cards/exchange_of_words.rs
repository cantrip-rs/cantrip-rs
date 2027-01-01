use cantrip_api::*;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "For as long as this enchantment remains on the battlefield, exchange the text boxes of those creatures" (CR 612.5, 701.12h, 611.2b):
/// with either creature an illegal target, or this enchantment gone, neither is ever affected (CR 701.12a, the rulings).
fn exchange_their_text_boxes(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let (Some(first), Some(second)) = (targets::object(g, item, 0), targets::object(g, item, 1)) {
        g.exchange_text_boxes(item.object, first, second, Duration::WhileSourceOnBattlefield);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exchange_their_text_boxes,
        "When this enchantment enters, choose two target creatures. For as long as this enchantment remains on the battlefield, exchange the text boxes of those creatures.",
    )
    .targets(&[targets::CREATURE.between(2, 2)])],
    ..oracle::EXCHANGE_OF_WORDS
};
