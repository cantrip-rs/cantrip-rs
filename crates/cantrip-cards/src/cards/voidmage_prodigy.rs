use cantrip_api::*;
use cantrip_mechanics::{effects, lands, morph, offering, targets};
use cantrip_oracle as oracle;

/// "{U}{U}, Sacrifice a Wizard: Counter target spell" (CR 602.2b, 701.6a). Morph {U} (CR 702.37).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{U}")), "Morph {U}")],
    abilities: &[ability(
        cost("{U}{U}").and(sacrifice(1, offering::of_subtype::<{ lands::sub(Subtype::Wizard) }>)),
        effects::counter_first_target,
        "{U}{U}, Sacrifice a Wizard: Counter target spell.",
    )
    .targets(&[targets::SPELL])],
    ..oracle::VOIDMAGE_PRODIGY
};
