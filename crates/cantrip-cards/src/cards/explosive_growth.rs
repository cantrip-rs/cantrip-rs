use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 until end of turn. If this spell was kicked, that creature gets +5/+5 until end of turn instead."
/// One effect, so a kicked spell gives +5/+5 only (CR 608.2c).
fn explosive(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        effects::target_creature_gets::<5, 5>(g, item)
    } else {
        effects::target_creature_gets::<2, 2>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{5}")),
    spell: spell(&[targets::CREATURE], explosive),
    ..oracle::EXPLOSIVE_GROWTH
};
