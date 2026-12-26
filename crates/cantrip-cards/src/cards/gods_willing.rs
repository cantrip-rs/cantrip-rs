use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains protection from the color of your choice until end of turn. Scry 1." The protection
/// is granted first (CR 608.2c), with the color chosen as it is carried out (CR 608.2d); the scry happens only while the
/// spell still has a legal target (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_you_control_gains_protection_from_chosen_color(g, item)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effect),
    ..oracle::GODS_WILLING
};
