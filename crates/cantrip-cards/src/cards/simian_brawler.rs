use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Discard a land card: This creature gets +1/+1 until end of turn." The discarded card must be a land card in hand (CR 701.9a),
/// so the cost is the discard of a land, not of any card.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard(1, targets::filters::land),
        effects::this_gets::<1, 1>,
        "Discard a land card: This creature gets +1/+1 until end of turn.",
    )],
    ..oracle::SIMIAN_BRAWLER
};
