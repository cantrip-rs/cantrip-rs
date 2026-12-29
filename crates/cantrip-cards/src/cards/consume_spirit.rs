use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Spend only black mana on X. Consume Spirit deals X damage to any target and you gain X life." (CR 107.3, 601.2h). The life is all of
/// X, however much damage the target takes, so it is not capped as Drain Life's is. With its one target gone the spell does not resolve,
/// so nothing is dealt and nothing is gained (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = u32::from(item.x);
    effects::damage_target_and_gain_life(g, item, x, x as i32)
}

pub static CARD: CardDef =
    CardDef { spell: spell(&[targets::ANY], effect), x_mana: XMana::only(Mana::B), ..oracle::CONSUME_SPIRIT };
