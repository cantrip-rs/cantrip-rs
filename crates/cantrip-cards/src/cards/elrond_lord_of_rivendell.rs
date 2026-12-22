use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring, triggers};
use cantrip_oracle as oracle;

/// "... scry 1. If this is the second time this ability has resolved this turn, the Ring tempts you." (CR 603.2, 701.22, 701.54a):
/// the scry always happens. `resolutions` counts the earlier resolutions this turn, not this one (as Jake Sisko's and Soulbright
/// Seeker's checks read it), so the second resolution sees one earlier and tempts; the first sees none and does not.
fn scry_then_the_ring_the_second_time(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let earlier = g.history().resolutions(item);
    effects::scry(g, item, 1)?;
    if earlier == 1 {
        the_ring::the_ring_tempts_you(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::CREATURE }>),
        scry_then_the_ring_the_second_time,
        "Whenever Elrond or another creature you control enters, scry 1. If this is the second time this ability has resolved this turn, the Ring tempts you.",
    )],
    ..oracle::ELROND_LORD_OF_RIVENDELL
};
