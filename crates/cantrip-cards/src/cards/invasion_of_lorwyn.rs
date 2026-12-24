use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Target non-Elf creature an opponent controls with power X or less, where X is the number of lands you control" (CR 115.1,
/// 608.2b): both sides counted as the target is chosen and again as the ability resolves.
fn small_non_elf_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    let lands = q.state().battlefield().iter().filter(|&&p| q.controller(p) == asker.controller && q.chars(p).is(CardType::Land)).count() as i32;
    targets::creature_not_of_subtype::<{ lands::sub(Subtype::Elf) }>(q, asker, t)
        && q.controller(id) != asker.controller
        && q.chars(id).power.is_some_and(|power| power <= lands)
}

pub static BACK: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_lands_you_control,
        "Winnowing Forces's power and toughness are each equal to the number of lands you control.",
    )
    .lost_pt(0, 0)],
    ..oracle::WINNOWING_FORCES
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::destroy_first_target,
        "When this Siege enters, destroy target non-Elf creature an opponent controls with power X or less, where X is the number of lands you control.",
    )
    .targets(&[target(small_non_elf_creature_an_opponent_controls)])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_LORWYN
};
