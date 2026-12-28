use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target legendary creature becomes a God in addition to its other types. Put a +1/+1 counter on it." (CR 205.1b, 611.2a,
/// 608.2c): the subtype is given with no duration, and "God" is read through this land's text (CR 612.2).
fn becomes_a_god(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let god = g.words(item.object).subtype(Subtype::God);
    g.add_effect(item.object, creature, EffectKind::AddSubtype(god), Duration::Indefinite);
    g.end_sentence();
    g.add_counters(creature, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}, {T}"),
            becomes_a_god,
            "{2}, {T}: Target legendary creature becomes a God in addition to its other types. Put a +1/+1 counter on it.",
        )
        .targets(&[targets::LEGENDARY_CREATURE]),
        ability(
            cost("{4}, {T}").and(SACRIFICE_THIS),
            effects::put_counters_on_target::<{ CounterKind::Indestructible as usize }, 1>,
            "{4}, {T}, Sacrifice this land: Put an indestructible counter on target God.",
        )
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::God) }>)]),
    ],
    ..oracle::TYRITE_SANCTUM
};
