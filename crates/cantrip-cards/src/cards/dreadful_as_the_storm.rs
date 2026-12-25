use cantrip_api::*;
use cantrip_mechanics::{effects, targets, the_ring};
use cantrip_oracle as oracle;

/// "Target creature has base power and toughness 5/5 until end of turn. The Ring tempts you." (CR 613.4b, 611.2a, 701.54): the
/// target, if still legal, gets the setting effect that ends at the cleanup step; the Ring then tempts you. A spell whose only target
/// is gone does not resolve at all (CR 608.2b), so the Ring does not tempt you then.
fn base_5_5_until_end_of_turn_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::set_first_target_base_pt::<5, 5>(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], base_5_5_until_end_of_turn_then_the_ring_tempts_you),
    ..oracle::DREADFUL_AS_THE_STORM
};
