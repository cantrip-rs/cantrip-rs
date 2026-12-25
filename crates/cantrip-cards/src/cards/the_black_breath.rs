use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring};
use cantrip_oracle as oracle;

/// "Creatures your opponents control get -1/-1 until end of turn. The Ring tempts you." (CR 611.2c, 701.54). The -1/-1 applies to
/// the creatures your opponents control as the spell resolves, not to creatures that enter later; the Ring then tempts you.
fn opponents_creatures_get_minus_one_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_your_opponents_control_get::<-1, -1>(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], opponents_creatures_get_minus_one_then_the_ring_tempts_you),
    ..oracle::THE_BLACK_BREATH
};
