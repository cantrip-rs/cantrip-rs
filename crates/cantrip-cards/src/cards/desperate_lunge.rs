use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+2 and gains flying until end of turn. You gain 2 life." (CR 611.2a, 702.9, 119.3): with
/// the creature no longer a legal target the spell does not resolve, so the life is not gained either (CR 608.2b).
fn target_creature_gets_two_two_and_flying_and_you_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_flying::<2, 2>(g, item)?;
    g.end_sentence();
    effects::gain_life(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], target_creature_gets_two_two_and_flying_and_you_gain_two),
    ..oracle::DESPERATE_LUNGE
};
