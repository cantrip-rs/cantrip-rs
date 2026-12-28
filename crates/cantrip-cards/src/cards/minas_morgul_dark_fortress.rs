use cantrip_api::*;
use cantrip_mechanics::{mana, targets};
use cantrip_oracle as oracle;

/// "Put a shadow counter on target creature. For as long as that creature has a shadow counter on it, it's a Wraith in addition
/// to its other types." (CR 122.1b, 205.1b, 611.2b, 612.2): the counter first, then an effect that lasts while the creature has a
/// shadow counter - any shadow counter, so it ends the moment the last one is gone, and never begins if none was put on it. The
/// word "Wraith" is read through the land's text.
fn shadow_and_wraith(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Shadow, 1);
    g.end_sentence();
    let wraith = g.words(item.object).subtype(Subtype::Wraith);
    g.add_effect(item.object, creature, EffectKind::AddSubtype(wraith), Duration::WhileCounter(CounterKind::Shadow));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        ability(
            cost("{3}{B}, {T}"),
            shadow_and_wraith,
            "{3}{B}, {T}: Put a shadow counter on target creature. For as long as that creature has a shadow counter on it, it's a Wraith in addition to its other types.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::MINAS_MORGUL_DARK_FORTRESS
};
