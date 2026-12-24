use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/1 red Elemental creature token with haste (CR 111.1, 111.4): what Lightning Coils makes, one for each charge counter.
static ELEMENTAL: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Elemental)
};

/// The intervening "if" of the upkeep ability: this artifact has five or more charge counters on it (CR 603.4, 122.1).
fn five_or_more_charge_counters(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::Charge) >= 5
}

/// "Remove all of them from it and create that many 3/1 red Elemental creature tokens with haste" (CR 122.1, 111.1). The tokens
/// come one for each counter that came off, none if this artifact has left (CR 400.7), and are the delayed ability's objects (CR 603.7c).
fn remove_all_charge_counters_and_create_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::Charge);
    let removed = g.remove_counters(item.object, CounterKind::Charge, counters);
    let created = tokens::create(g, item.controller, &ELEMENTAL, removed as u32)?;
    delayed::at_next_end_step_about(g, item, 0, &created);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::NONTOKEN_CREATURE_YOU_CONTROL_DIES,
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>,
            "Whenever a nontoken creature you control dies, put a charge counter on this artifact.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            remove_all_charge_counters_and_create_elementals,
            "At the beginning of your upkeep, if this artifact has five or more charge counters on it, remove all of them from it and create that many 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the next end step.",
        )
        .condition(five_or_more_charge_counters),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile them at the beginning of the next end step.")],
    ..oracle::LIGHTNING_COILS
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL];
