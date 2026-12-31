use cantrip_api::*;
use cantrip_mechanics::{redirection, replacements};
use cantrip_oracle as oracle;

/// "... prevent half that damage, rounded up": of the damage as the effects applied before it have left it (CR 616.1f), so
/// 3 damage has 2 of it prevented and 1 dealt, and 1 damage is all prevented.
fn half_rounded_up(_: &dyn Query, _: &Asker, d: &DamageEvent) -> u32 {
    d.amount.div_ceil(2)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        replacements::damage_to_an_opponent_or_their_permanent,
        replacements::double_that_damage,
        "deals double that damage to an opponent or their permanent instead",
    )],
    preventions: &[PreventionDef { hint: "prevents half that damage, rounded up", applies: redirection::to_you_or_a_permanent_you_control, amount: PreventionAmount::Relative(half_rounded_up), then: None }],
    ..oracle::GISELA_BLADE_OF_GOLDNIGHT
};
