use cantrip_api::*;
use cantrip_mechanics::{effects, emerge, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

/// "When you cast this spell, creatures you control get +2/+2 and gain trample until end of turn." It resolves before the
/// creature does, whatever becomes of the spell (CR 601.2i, 603.3b), so Decimator itself is not among the creatures pumped.
fn pump_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_and_trample_creatures_you_control(g, item, 2, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{6}{G}{G}{G}"), targets::filters::creature, "Emerge {6}{G}{G}{G}")],
    abilities: &[triggered(CAST_THIS_SPELL, pump_and_trample, "When you cast this spell, creatures you control get +2/+2 and gain trample until end of turn.")],
    ..oracle::DECIMATOR_OF_THE_PROVINCES
};
