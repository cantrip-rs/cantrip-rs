use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{G}, Sacrifice this creature: Proliferate." (CR 602.2b, 701.34a): the Longlegs is sacrificed as a cost, so it is gone before the
/// proliferate and is not a candidate; choosing none is legal.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(SACRIFICE_THIS),
        effects::proliferate,
        "{1}{G}, Sacrifice this creature: Proliferate.",
    )],
    ..oracle::COPPER_LONGLEGS
};
