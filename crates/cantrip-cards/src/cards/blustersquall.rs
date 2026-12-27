use cantrip_api::*;
use cantrip_mechanics::{overload, targets};
use cantrip_oracle as oracle;

/// "Tap target creature you don't control." Overloaded (CR 702.96a), it taps each creature you don't control. The
/// creatures are those the spell affects as it resolves (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_dont_control(g, item);
    g.tap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL], effect),
    overload: Some(mana("{3}{U}")),
    ..oracle::BLUSTERSQUALL
};
