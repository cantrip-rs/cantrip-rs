use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Activate only if this creature's power is 4 or greater." (CR 602.5b, 208.1): the power now, with the effects on it,
/// judged as the ability is activated and not again as it resolves (its ruling).
fn this_power_at_least_4(q: &dyn Query, asker: &Asker) -> bool {
    q.chars(asker.source).power.unwrap_or(0) >= 4
}

/// "{T}: Target creature gets +4/+4 until end of turn." (CR 611.2a, 613.4c)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::target_creature_gets::<4, 4>,
        "{T}: Target creature gets +4/+4 until end of turn. Activate only if this creature's power is 4 or greater.",
    )
    .targets(&[targets::CREATURE])
    .condition(this_power_at_least_4)],
    ..oracle::GREENHILT_TRAINEE
};
