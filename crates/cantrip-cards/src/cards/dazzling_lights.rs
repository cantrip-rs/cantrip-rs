use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets -3/-0 until end of turn. Surveil 2." (CR 611.2a, 701.25a): two sentences, so two instructions in order
/// (CR 608.2c). If the target is gone the whole spell fizzles and nothing is surveilled (CR 608.2b).
fn shrink_then_surveil_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-3, 0>(g, item)?;
    g.end_sentence();
    effects::surveil(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], shrink_then_surveil_two),
    ..oracle::DAZZLING_LIGHTS
};
