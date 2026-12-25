use cantrip_api::*;
use cantrip_mechanics::{counter_target_ability, snow, targets};
use cantrip_oracle as oracle;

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
    .targets(&[target(targets::activated_ability_filter)])
    .condition(snow::four_or_more_snow_permanents)],
    ..oracle::RIMEWIND_CRYOMANCER
};
