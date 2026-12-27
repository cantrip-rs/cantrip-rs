use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 until end of turn. Regenerate it." (CR 611.2a, 701.19a): both are about the one target, and with it
/// illegal as the spell resolves nothing happens (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 0>(g, item)?;
    g.end_sentence();
    regenerate::target_effect(g, item)
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::UNNATURAL_ENDURANCE
};
