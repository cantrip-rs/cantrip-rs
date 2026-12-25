use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::enters_or_you_cast_a_spell_with_mana_value_at_least::<6>(),
        effects::may_return_first_target_to_hand,
        "When Brinelin enters and whenever you cast a spell with mana value 6 or greater, you may return target nonland permanent to its owner's hand.",
    )
    .targets(&[targets::NONLAND_PERMANENT])],
    ..oracle::BRINELIN_THE_MOON_KRAKEN
};
