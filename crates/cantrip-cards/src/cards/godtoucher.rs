use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Target creature with power 5 or greater" (CR 115.1): judged as it is chosen and again as the ability resolves (CR 608.2b).
fn creature_with_power_five_or_greater(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|v| v >= 5))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}").and(TAP),
        prevention::all_to_target_this_turn,
        "{1}{W}, {T}: Prevent all damage that would be dealt to target creature with power 5 or greater this turn.",
    )
    .targets(&[target(creature_with_power_five_or_greater)])],
    granted_preventions: &[prevention::ANY_DAMAGE.text(
        "Prevent all damage that would be dealt to target creature with power 5 or greater this turn.",
    )],
    ..oracle::GODTOUCHER
};
