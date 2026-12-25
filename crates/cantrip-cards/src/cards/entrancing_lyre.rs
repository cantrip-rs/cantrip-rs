use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with power X or less" (CR 107.3a, 115.1): X is announced before the target is chosen (CR 601.2b-c) and
/// read again as the ability resolves (CR 608.2b).
fn creature_with_power_x_or_less(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.announced_x().is_none_or(|x| q.chars(id).power.is_some_and(|power| i64::from(power) <= i64::from(x))))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{X}").and(TAP),
            effects::tap_target_it_doesnt_untap_while_this_remains_tapped,
            "{X}, {T}: Tap target creature with power X or less. It doesn't untap during its controller's untap step for as long as this artifact remains tapped.",
        )
        .targets(&[target(creature_with_power_x_or_less)])
        .targets_after_x(),
    ],
    may_not_untap: true,
    ..oracle::ENTRANCING_LYRE
};
