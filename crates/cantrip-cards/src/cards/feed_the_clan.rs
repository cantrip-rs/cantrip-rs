use cantrip_api::*;
use cantrip_mechanics::{effects, ferocious};
use cantrip_oracle as oracle;

/// "You gain 5 life. Ferocious — You gain 10 life instead if you control a creature with power 4 or greater." (CR 207.2c, 119.3,
/// 608.2c): asked as this resolves (the ruling).
fn feed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let life = if ferocious::you_control(g, item.controller) { 10 } else { 5 };
    effects::gain_life(g, item, life)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], feed), ..oracle::FEED_THE_CLAN };
