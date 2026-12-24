use cantrip_api::*;
use cantrip_mechanics::bolster;
use cantrip_oracle as oracle;

/// "You gain 4 life. Bolster 2.": in the order written (CR 608.2c), the life with no creature to bolster too.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 4);
    bolster::effect::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::HONORS_REWARD
};
