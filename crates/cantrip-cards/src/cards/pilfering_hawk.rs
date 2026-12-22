use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{S}, {T}: Draw a card, then discard a card." The shared draw-then-discard effect (CR 121.1, 701.9), drawing one and discarding one
/// (the drawn card may be the one discarded).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{S}, {T}"),
        effects::draw_then_discard::<1, 1>,
        "{S}, {T}: Draw a card, then discard a card. ({S} can be paid with one mana from a snow source.)",
    )],
    ..oracle::PILFERING_HAWK
};
