use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with power X or less" (CR 115.1, 107.3a): X is announced before the target is chosen (CR 601.2b-c) and read
/// again as the ability resolves (CR 608.2b), so a creature whose power has grown past X by then is no legal target.
fn creature_with_power_x_or_less(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.chars(id).is(CardType::Creature)
        && q.announced_x().is_none_or(|x| q.chars(id).power.is_some_and(|power| i64::from(power) <= i64::from(x))))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{X}").and(TAP),
        effects::target_creature_cant_be_blocked_this_turn,
        "{X}, {T}: Target creature with power X or less can't be blocked this turn.",
    )
    .targets(&[target(creature_with_power_x_or_less)])
    .targets_after_x()],
    ..oracle::MINAMO_SIGHTBENDER
};
