use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Untap up to two target creatures. They each get +2/+2 until end of turn" (CR 608.2c, 611.2a, 701.26b): the targets
/// still legal as the spell resolves (CR 608.2b), untapped at one time; the pump is the next sentence.
fn untap_and_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_targets(g, item)?;
    g.end_sentence();
    effects::targets_get::<2, 2>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], untap_and_pump),
    ..oracle::SYNCHRONIZED_STRIKE
};
