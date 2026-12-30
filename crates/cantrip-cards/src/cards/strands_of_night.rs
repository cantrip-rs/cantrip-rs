use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}{B}").and(life(2)).and(sacrifice(1, targets::filters::land_type::<{ lands::sub(Subtype::Swamp) }>)),
        effects::return_first_target_to_battlefield,
        "{B}{B}, Pay 2 life, Sacrifice a Swamp: Return target creature card from your graveyard to the battlefield.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::STRANDS_OF_NIGHT
};
