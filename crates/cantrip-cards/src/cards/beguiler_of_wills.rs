use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with power less than or equal to the number of creatures you control" (CR 115.1), counted as the ability is
/// activated and again as it resolves (CR 608.2b).
fn power_within_your_creatures(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let yours = q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).count();
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|power| power <= yours as i32))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::gain_control_of_target,
        "{T}: Gain control of target creature with power less than or equal to the number of creatures you control.",
    )
    .targets(&[target(power_within_your_creatures)])],
    ..oracle::BEGUILER_OF_WILLS
};
