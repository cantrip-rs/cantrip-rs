use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, lands, targets};
use cantrip_oracle as oracle;

/// "Olivia Voldaren deals 1 damage to another target creature. That creature becomes a Vampire in addition to its other types. Put a
/// +1/+1 counter on Olivia Voldaren." (CR 120.3, 205.1b, 608.2c, 611.2a): the type has no end, and comes even if the damage was
/// prevented.
fn bite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    damage_target(g, item, 0, 1);
    g.end_sentence();
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    g.add_effect(item.object, creature, EffectKind::AddSubtype(vampire), Duration::Indefinite);
    g.end_sentence();
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{R}"),
            bite,
            "{1}{R}: Olivia Voldaren deals 1 damage to another target creature. That creature becomes a Vampire in addition to its other types. Put a +1/+1 counter on Olivia Voldaren.",
        )
        .targets(&[targets::OTHER_CREATURE]),
        ability(
            cost("{3}{B}{B}"),
            effects::gain_control_of_target_while_you_control_source,
            "{3}{B}{B}: Gain control of target Vampire for as long as you control Olivia Voldaren.",
        )
        .targets(&[target(targets::permanent_of_subtype::<{ lands::sub(Subtype::Vampire) }>)]),
    ],
    ..oracle::OLIVIA_VOLDAREN
};
