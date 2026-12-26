use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw two cards. If this spell was kicked, draw three cards instead." (CR 702.33): the number of cards drawn is chosen as the
/// spell resolves, from whether its kicker was paid (CR 608.2c).
fn field_research(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = if item.kicked > 0 { 3 } else { 2 };
    effects::draw(g, item, n)
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{U}")),
    spell: spell(&[], field_research),
    ..oracle::FIELD_RESEARCH
};
