use cantrip_api::*;
use cantrip_mechanics::effects::this_gets;
use cantrip_oracle as oracle;

/// "Discard a card: This creature gets +1/+1 until end of turn." (CR 602.2b, 611.2a): the discard is a cost, so any card in
/// hand may be discarded, one with madness included (its madness trigger then goes on the stack, CR 702.35a). Each activation
/// is its own ability, so two discards give +2/+2.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        this_gets::<1, 1>,
        "Discard a card: This creature gets +1/+1 until end of turn.",
    )],
    madness: Some(mana("{2}{B}")),
    ..oracle::HELL_MONGREL
};
