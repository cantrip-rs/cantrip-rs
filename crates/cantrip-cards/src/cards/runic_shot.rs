use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target tapped creature. If this spell was kicked, scry 2." (CR 608.2b, 702.33e): an illegal target fizzles the
/// spell, so no scry. The scry happens only when the kicker was paid.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    if item.kicked > 0 {
        effects::scry_two(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{U}")),
    spell: spell(&[targets::TAPPED_CREATURE], effect),
    ..oracle::RUNIC_SHOT
};
