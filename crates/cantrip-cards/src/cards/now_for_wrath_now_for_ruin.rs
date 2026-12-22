use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature you control. They gain vigilance until end of turn. The Ring tempts you." (CR 122.1,
/// 611.2c, 702.20): the counters and the vigilance go on the creatures you control as the spell resolves, and the next sentence
/// affects those same creatures only. The Ring then tempts you, even when you control no creature (ruling on the Ring tempting).
fn counter_each_creature_and_vigilance_then_the_ring_tempts_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_each_creature_you_control_which_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Vigilance]).0 }>(g, item)?;
    the_ring::the_ring_tempts_you(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], counter_each_creature_and_vigilance_then_the_ring_tempts_you),
    ..oracle::NOW_FOR_WRATH_NOW_FOR_RUIN
};
