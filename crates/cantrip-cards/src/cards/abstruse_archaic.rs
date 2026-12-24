use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "Target activated or triggered ability you control from a colorless source" (CR 115.1, 105.2c, 113.7a): an ability on the
/// stack (a mana ability never is, CR 605.3b) that the asker controls, whose source has no color, as the source last existed if
/// it has left the battlefield.
fn your_ability_from_a_colorless_source(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Ability(serial) = t else { return false };
    q.state().stack.iter().any(|i| {
        i.kind != StackKind::Spell && i.serial == serial && i.controller == asker.controller && q.chars(i.object).colors.is_empty()
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(TAP),
        copy::copy_target_ability,
        "{1}, {T}: Copy target activated or triggered ability you control from a colorless source. You may choose new targets for the copy.",
    )
    .targets(&[target(your_ability_from_a_colorless_source)])],
    ..oracle::ABSTRUSE_ARCHAIC
};
