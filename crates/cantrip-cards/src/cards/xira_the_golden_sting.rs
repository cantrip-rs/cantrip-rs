use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 black Insect creature token with flying (CR 111.4), made by Xira's delayed trigger. Not the black-and-green one: the
/// token is black alone.
pub static INSECT_BLACK_FLYING: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..token!(Insect)
};

pub static EXTRA: &[&CardDef] = &[&INSECT_BLACK_FLYING];

/// "Another target creature without an egg counter on it" (CR 115.1): a creature that is not Xira and has no egg counter (CR 122.1).
fn another_creature_without_an_egg(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if id != asker.source && q.obj(id).counters(CounterKind::Egg) == 0)
}

/// "Put an egg counter on another target creature" (CR 122.1): the target, if still legal (CR 608.2b), gets an egg counter, and
/// the delayed triggered ability that watches it is created (CR 603.7), with Xira's controller as its controller.
fn put_an_egg_on_another_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::Egg, 1);
    g.delayed_trigger(DelayedWhen::WhenEvent, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Object(creature));
    Ok(())
}

/// "When that creature dies" (CR 700.4): the creature the delayed ability watches going from the battlefield to a graveyard. Its
/// egg counter is read as it was when it died (CR 603.10a), the intervening "if" checked as it triggers.
fn dies_with_an_egg(q: &dyn Query, creature: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, to, .. }
            if *old == creature && from.is(ZoneKind::Battlefield) && to.is(ZoneKind::Graveyard) && q.obj(creature).counters(CounterKind::Egg) > 0 =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Draw a card and create a 1/1 black Insect creature token with flying": for Xira's controller. The creature is read as it was when
/// it died (CR 608.2h), so the intervening "if" can't have changed and needs no second look (CR 603.4).
fn draw_and_make_an_insect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    tokens::create(g, item.controller, &INSECT_BLACK_FLYING, 1)?;
    Ok(())
}

/// The delayed triggered ability `put_an_egg_on_another_creature` creates (delayed ability 0, CR 603.7).
pub const DIES_WITH_AN_EGG: AbilityDef = triggered(
    when(EventMask::ZONE_CHANGE, dies_with_an_egg),
    draw_and_make_an_insect,
    "When that creature dies, if it has an egg counter on it, draw a card and create a 1/1 black Insect creature token with flying.",
);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        put_an_egg_on_another_creature,
        "Whenever Xira attacks, put an egg counter on another target creature without an egg counter on it.",
    )
    .targets(&[target(another_creature_without_an_egg)])],
    delayed: &[DIES_WITH_AN_EGG],
    ..oracle::XIRA_THE_GOLDEN_STING
};
