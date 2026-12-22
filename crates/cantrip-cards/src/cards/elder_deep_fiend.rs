use cantrip_api::*;
use cantrip_mechanics::{effects, emerge, targets, triggers::CAST_THIS_SPELL};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[emerge::way(mana("{5}{U}{U}"), targets::filters::creature, "Emerge {5}{U}{U}")],
    abilities: &[triggered(
        CAST_THIS_SPELL,
        effects::tap_targets,
        "When you cast this spell, tap up to four target permanents.",
    )
    .targets(&[targets::PERMANENT.between(0, 4)])],
    ..oracle::ELDER_DEEP_FIEND
};
