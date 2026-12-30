use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Untap two target creatures. Each of them gets +1/+1 until end of turn" (CR 608.2c, 611.2a, 701.26b): the targets
/// still legal as the spell resolves (CR 608.2b), untapped at one time; the pump is the next sentence.
fn untap_and_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::untap_targets(g, item)?;
    g.end_sentence();
    effects::targets_get::<1, 1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(2, 2)], untap_and_pump),
    ..oracle::HOPE_AND_GLORY
};
