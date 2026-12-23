use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

/// "Target instant or sorcery spell you control with mana value X" (CR 115.1, 109.5, 107.3a, 202.3): the X announced with the
/// activation (`mana_value_is_x`), the spell being one the ability's controller controls and is an instant or a sorcery.
fn instant_or_sorcery_spell_you_control_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::instant_or_sorcery_spell_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.controller(id) == asker.controller && targets::mana_value_is_x(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{U}").and(TAP), |g, item| effects::draw(g, item, 1), "{3}{U}, {T}: Draw a card."),
        ability(cost("{X}{R}").and(TAP), copy::copy_target_spell, "{X}{R}, {T}: Copy target instant or sorcery spell you control with mana value X. You may choose new targets for the copy.")
            .targets(&[target(instant_or_sorcery_spell_you_control_with_mana_value_x)])
            .targets_after_x(),
    ],
    ..oracle::LEAGUE_GUILDMAGE
};
