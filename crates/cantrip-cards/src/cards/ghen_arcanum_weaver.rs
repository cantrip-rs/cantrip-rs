use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R}{W}{B}").and(TAP).and(sacrifice(1, targets::filters::enchantment)),
        effects::return_first_target_to_battlefield,
        "{R}{W}{B}, {T}, Sacrifice an enchantment: Return target enchantment card from your graveyard to the battlefield.",
    )
    .targets(&[targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::GHEN_ARCANUM_WEAVER
};
