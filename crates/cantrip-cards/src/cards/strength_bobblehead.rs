use cantrip_api::*;
use cantrip_mechanics::{permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Put X +1/+1 counters on target creature, where X is the number of Bobbleheads you control." (CR 122.1a, 608.2b, 608.2h): X is
/// counted once, as the ability resolves (the ruling), so an artifact sacrificed in response no longer counts.
fn counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = permanents_with_subtype_you_control(g, item.controller, g.words(item.object).subtype(Subtype::Bobblehead));
    g.add_counters(creature, CounterKind::PlusOne, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{3}, {T}"),
            counters,
            "{3}, {T}: Put X +1/+1 counters on target creature, where X is the number of Bobbleheads you control. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::STRENGTH_BOBBLEHEAD
};
