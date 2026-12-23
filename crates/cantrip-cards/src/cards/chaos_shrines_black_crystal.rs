use cantrip_api::*;
use cantrip_mechanics::{choose, select, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature you control dies" (CR 700.4, 603.10a, 111.7): `triggers::nontoken_creature_you_control_dies`, about the
/// creature, from which "it" finds the card to exile. A Crystal that is no creature does not trigger on itself.
fn about_a_nontoken_creature_of_yours_that_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    triggers::nontoken_creature_you_control_dies(q, me, event).and(Fired::about(Target::Object(*old)))
}

/// "Exile it" for "whenever a nontoken creature you control dies" (CR 400.7e, 607.2a): each card the creature became in the
/// graveyard, exiled and linked to this artifact, as long as it is still in the graveyard (a replacement may have sent it
/// elsewhere). The creature is the trigger's subject.
fn exile_it_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(old) = item.subject else { return Ok(()) };
    let cards: Vec<ObjectId> = g.found_all_after_move(old).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Graveyard)).collect();
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "You may put a creature card exiled with this artifact onto the battlefield under your control with a finality counter on it"
/// (CR 603.5, 122.6, 607.2a): the choice is optional, none chosen puts nothing; the counter is on it as it enters.
fn may_put_an_exiled_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let linked = g.linked(item);
    let eligible: Vec<ObjectId> = g.exiled_with(linked).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    if eligible.is_empty() {
        return Ok(());
    }
    if let Some(&card) = choose::select(g, item.controller, item.object, Purpose::PutOntoBattlefield, eligible, select::creature_cards(select::up_to(1)))?.first() {
        g.put_onto_battlefield_with_counters(card, item.controller, false, &[(CounterKind::Finality, 1)])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, about_a_nontoken_creature_of_yours_that_dies),
            exile_it_with_this,
            "Whenever a nontoken creature you control dies, exile it.",
        ),
        triggered(
            triggers::YOUR_UPKEEP,
            may_put_an_exiled_creature_card,
            "At the beginning of your upkeep, you may put a creature card exiled with Chaos Shrine's Black Crystal onto the battlefield under your control with a finality counter on it.",
        ),
    ],
    ..oracle::CHAOS_SHRINES_BLACK_CRYSTAL
};
