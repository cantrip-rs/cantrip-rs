use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::{copy, cost_reduction, triggers};
use cantrip_oracle as oracle;

const REMOVE_AND_TRANSFORM: Question =
    Question::new("RemoveChargeCountersToTransform", "remove the charge counters from {source} and transform it?", "All of them are removed", "Transform", "Don't");

/// "Put a charge counter on this artifact. Then if there are four or more charge counters on it, you may remove those counters and
/// transform it." (CR 122.1, 608.2c-d): counted after the counter is put on.
fn charge_then_may_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amulet = item.object;
    g.add_counters(amulet, CounterKind::Charge, 1);
    let charges = g.obj(amulet).counters(CounterKind::Charge);
    if charges >= 4 && ask_may(g, item.controller, amulet, Purpose::Ask(&REMOVE_AND_TRANSFORM))? {
        g.remove_counters(amulet, CounterKind::Charge, charges);
        g.transform_by(amulet, item)?;
    }
    Ok(())
}

/// "When that mana is spent to cast an instant or sorcery spell" (CR 603.7a, 106.3): once for each such mana, wherever Primal
/// Wellspring has gone by then. The spell is the trigger's subject ("that spell").
fn spent_on_an_instant_or_sorcery(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::SpellCast { spell, .. } if q.chars(spell).is(CardType::Instant) || q.chars(spell).is(CardType::Sorcery) => Fired::about(Target::Object(spell)),
        _ => None,
    }
}

pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add_any_color(1).when_spent(0),
        "{T}: Add one mana of any color. When that mana is spent to cast an instant or sorcery spell, copy that spell and you may choose new targets for the copy.",
    )],
    delayed: &[triggered(
        when_asked(EventMask::SPELL_CAST, spent_on_an_instant_or_sorcery),
        copy::copy_the_cast_spell,
        "When that mana is spent to cast an instant or sorcery spell, copy that spell and you may choose new targets for the copy.",
    )],
    ..oracle::PRIMAL_WELLSPRING
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        charge_then_may_transform,
        "Whenever you cast an instant or sorcery spell, put a charge counter on this artifact. Then if there are four or more charge counters on it, you may remove those counters and transform it.",
    )],
    cost_changes: &[cost_reduction::instants_and_sorceries_you_cast_cost_less::<1>],
    back: Some(&BACK),
    ..oracle::PRIMAL_AMULET
};
