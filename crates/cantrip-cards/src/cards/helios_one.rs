use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonland permanent with mana value X" (CR 115.1, 107.3a, 202.3): a nonland permanent, judged as the ability
/// is put on the stack and again as it resolves (CR 608.2b), whose mana value is the X announced for it (`targets_after_x`).
fn nonland_permanent_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONLAND_PERMANENT.filter)(q, asker, t) && matches!(t, Target::Object(id) if targets::mana_value_is_x(q, id))
}

/// HELIOS One is a land (CR 305.1) with three abilities: "{T}: Add {C}." (CR 605.1a), "{1}, {T}: You get {E}" (CR 107.14), and
/// "{3}, {T}, Pay X {E}, Sacrifice this land: Destroy target nonland permanent with mana value X. Activate only as a sorcery."
/// The last names X in its costs, so X is announced and the target is chosen after it (CR 601.2b-c, 601.2h), and it is sacrificed
/// as a cost (CR 118.3).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{1}").and(TAP), effects::you_get_energy::<1>, "{1}, {T}: You get {E} (an energy counter)."),
        ability(
            cost("{3}").and(TAP).and(pay_x_energy()).and(SACRIFICE_THIS),
            effects::destroy_first_target,
            "{3}, {T}, Pay X {E}, Sacrifice this land: Destroy target nonland permanent with mana value X. Activate only as a sorcery.",
        )
        .targets(&[TargetSpec { filter: nonland_permanent_with_mana_value_x, ..targets::NONLAND_PERMANENT }])
        .targets_after_x()
        .sorcery_speed(),
    ],
    ..oracle::HELIOS_ONE
};
