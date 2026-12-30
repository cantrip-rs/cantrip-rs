use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}{W}").and(TAP).and(SACRIFICE_THIS),
        effects::return_first_target_to_battlefield,
        "{4}{W}, {T}, Sacrifice this artifact: Return target artifact card from your graveyard to the battlefield.",
    )
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::PROTOMATTER_POWDER
};
