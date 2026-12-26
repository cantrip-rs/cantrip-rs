use cantrip_api::*;
use cantrip_mechanics::statics::{itself_with_threshold, plus_pt};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(TAP).and(SACRIFICE_THIS),
        effects::destroy_first_target,
        "{G}, {T}, Sacrifice this creature: Destroy target enchantment.",
    )
    .targets(&[targets::ENCHANTMENT])],
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_threshold,
        plus_pt::<1, 1>,
        "Threshold \u{2014} This creature gets +1/+1 as long as there are seven or more cards in your graveyard.",
    )],
    ..oracle::NANTUKO_CALMER
};
