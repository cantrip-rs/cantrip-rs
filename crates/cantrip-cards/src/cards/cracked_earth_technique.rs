use cantrip_api::*;
use cantrip_mechanics::earthbend;
use cantrip_oracle as oracle;

/// "Earthbend 3, then earthbend 3. You gain 3 life." (CR 701.66a, 115.3, 608.2b-c): two instructions, each with its own "target
/// land you control" (slots 0 and 1, which may be the same land, the 2025-10-02 ruling), then the life.
fn earthbend_twice_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    earthbend::earthbend_target(g, item, 0, 3)?;
    g.end_sentence();
    earthbend::earthbend_target(g, item, 1, 3)?;
    g.end_sentence();
    g.gain_life(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[earthbend::TARGET, earthbend::TARGET], earthbend_twice_and_gain_life),
    delayed: &[earthbend::RETURN],
    ..oracle::CRACKED_EARTH_TECHNIQUE
};
