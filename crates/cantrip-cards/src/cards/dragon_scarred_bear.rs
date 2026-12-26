use cantrip_api::*;
use cantrip_mechanics::{regenerate, your_creatures_have_total_power_at_least};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}"), regenerate::this_effect, "Formidable \u{2014} {1}{G}: Regenerate this creature. Activate only if creatures you control have total power 8 or greater.")
        .condition(your_creatures_have_total_power_at_least::<8>)],
    ..oracle::DRAGON_SCARRED_BEAR
};
