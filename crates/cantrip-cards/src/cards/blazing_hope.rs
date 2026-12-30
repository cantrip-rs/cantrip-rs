use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with power greater than or equal to your life total." (CR 115.1, 608.2b)
fn creature_with_power_at_least_your_life(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let life = q.state().player(asker.controller).life;
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|power| power >= life))
}

/// "Exile target creature with power greater than or equal to your life total." (CR 608.2c)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(creature_with_power_at_least_your_life)], effects::exile_first_target),
    ..oracle::BLAZING_HOPE
};
