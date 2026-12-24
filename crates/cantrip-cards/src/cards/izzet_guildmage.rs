use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Target instant spell you control with mana value 2 or less" (CR 115.1, 109.5, 202.3): a spell on the stack that the ability's
/// controller controls, is an instant, and has mana value 2 or less. A copy of an instant has the same type and mana value.
fn instant_spell_you_control_with_mana_value_at_most_two(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::spell_with_mana_value_at_most::<2>(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) == asker.controller && q.chars(id).is(CardType::Instant))
}

/// "Target sorcery spell you control with mana value 2 or less" (CR 115.1, 109.5, 202.3), as above with sorcery.
fn sorcery_spell_you_control_with_mana_value_at_most_two(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::spell_with_mana_value_at_most::<2>(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) == asker.controller && q.chars(id).is(CardType::Sorcery))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}{U}"),
            copy::copy_target_spell,
            "{2}{U}: Copy target instant spell you control with mana value 2 or less. You may choose new targets for the copy.",
        )
        .targets(&[target(instant_spell_you_control_with_mana_value_at_most_two)]),
        ability(
            cost("{2}{R}"),
            copy::copy_target_spell,
            "{2}{R}: Copy target sorcery spell you control with mana value 2 or less. You may choose new targets for the copy.",
        )
        .targets(&[target(sorcery_spell_you_control_with_mana_value_at_most_two)]),
    ],
    ..oracle::IZZET_GUILDMAGE
};
