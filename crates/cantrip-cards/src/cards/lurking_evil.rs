use cantrip_api::*;
use cantrip_mechanics::cost_reduction;
use cantrip_mechanics::effects::{becomes_creature_for_good, CreatureForm};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::NONE,
        |g, item| becomes_creature_for_good(g, item, &CreatureForm::new(4, 4, &[Subtype::Phyrexian, Subtype::Horror]).with(&[Keyword::Flying])),
        "Pay half your life, rounded up: This enchantment becomes a 4/4 Phyrexian Horror creature with flying.",
    )
    .cost_change(cost_reduction::half_your_life)],
    ..oracle::LURKING_EVIL
};
