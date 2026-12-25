use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}, {T}"),
            copy::copy_target_ability,
            "{2}, {T}: Copy target activated or triggered ability you control. You may choose new targets for the copy.",
        )
        .targets(&[targets::YOUR_ACTIVATED_OR_TRIGGERED_ABILITY]),
        ability(
            cost("{3}, {T}"),
            copy::copy_target_spell,
            "{3}, {T}: Copy target instant or sorcery spell you control. You may choose new targets for the copy.",
        )
        .targets(&[targets::INSTANT_OR_SORCERY_SPELL_YOU_CONTROL]),
        ability(
            cost("{4}, {T}"),
            copy::copy_target_spell_as_it_is,
            "{4}, {T}: Copy target permanent spell you control. (The copy becomes a token.)",
        )
        .targets(&[targets::PERMANENT_SPELL_YOU_CONTROL]),
    ],
    ..oracle::LITHOFORM_ENGINE
};
