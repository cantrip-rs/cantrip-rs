use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. If this spell was foretold, scry 2." With its only target illegal the spell doesn't resolve, so nobody
/// scries (CR 608.2b, the ruling); a creature that is not destroyed (indestructible) does not stop the scry.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    if foretell::was_foretold(g, item.object) { effects::scry_two(g, item) } else { Ok(()) }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{B}")),
    ..oracle::POISON_THE_CUP
};
