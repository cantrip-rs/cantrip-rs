use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, snow};
use cantrip_oracle as oracle;

/// "Target activated ability" (CR 115.1, 602.2a): one on the stack, whoever controls it. A mana ability never is there (CR 605.3b).
fn activated_ability(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Ability(serial) if q.state().stack.iter().any(|i| i.serial == serial && i.kind == StackKind::Activated))
}

/// "Counter target activated ability" (CR 701.6a).
fn counter_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_target_ability(g, item, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}, {T}"),
        counter_it,
        "{1}, {T}: Counter target activated ability. Activate only if you control four or more snow permanents.",
    )
    .targets(&[target(activated_ability)])
    .condition(snow::four_or_more_snow_permanents)],
    ..oracle::RIMEWIND_CRYOMANCER
};
