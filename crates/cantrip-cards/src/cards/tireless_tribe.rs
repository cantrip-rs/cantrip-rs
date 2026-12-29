use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card: This creature gets +0/+4 until end of turn." (CR 602.2b, 611.2a): the discard is a cost, so any card in
/// hand may be discarded. Each activation is its own ability, so two discards give +0/+8.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        effects::this_gets::<0, 4>,
        "Discard a card: This creature gets +0/+4 until end of turn.",
    )],
    ..oracle::TIRELESS_TRIBE
};
