use cantrip_api::*;
use cantrip_mechanics::{effects, lands, offering, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    optional_cost: Some(offering::optional(offering::of_subtype::<{ lands::sub(Subtype::Fox) }>)),
    labels: &["Cast without offering", "Fox offering: Sacrifice a Fox"],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::a_creature_attacks),
        effects::may_gain_1_life,
        "Whenever a creature attacks, you may gain 1 life.",
    )],
    ..oracle::PATRON_OF_THE_KITSUNE
};
