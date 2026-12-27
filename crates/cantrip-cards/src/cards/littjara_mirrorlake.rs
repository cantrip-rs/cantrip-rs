use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target creature you control, except it enters with an additional +1/+1 counter on it" (CR 707.2,
/// 122.6a, 614.1c): the counter is no part of the token's copiable values.
fn copy_with_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let values = g.copiable_values(creature);
    g.create_token_copies_with_counters(values, item.controller, 1, &[(CounterKind::PlusOne, 1)])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::U), "{T}: Add {U}."),
        ability(
            cost("{2}{G}{G}{U}").and(TAP).and(SACRIFICE_THIS),
            copy_with_a_counter,
            "{2}{G}{G}{U}, {T}, Sacrifice this land: Create a token that's a copy of target creature you control, except it enters with an additional +1/+1 counter on it. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL])
        .sorcery_speed(),
    ],
    ..oracle::LITTJARA_MIRRORLAKE
};
