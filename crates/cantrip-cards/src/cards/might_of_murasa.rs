use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +3/+3 until end of turn. If this spell was kicked, that creature gets +5/+5 until end of turn
/// instead." One effect, so a kicked spell gives +5/+5 only (CR 608.2c).
fn might(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.kicked > 0 {
        effects::target_creature_gets::<5, 5>(g, item)
    } else {
        effects::target_creature_gets::<3, 3>(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{2}{G}")),
    spell: spell(&[targets::CREATURE], might),
    ..oracle::MIGHT_OF_MURASA
};
