use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Frog you control attacks" (CR 508.3a): "Frog" read through this card's words (CR 612.2).
fn a_frog_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_attacks(q, me, event)?;
    q.chars(fired.subject.object()?).has_subtype(q.words(me.source).subtype(Subtype::Frog)).then_some(fired)
}

/// "Whenever a permanent card is put into your graveyard from your library" (CR 110.4a, 603.2, 603.6): each card is its own
/// trigger, whatever put it there.
fn a_permanent_card_reaches_your_graveyard_from_your_library(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::cards_put_into_your_graveyard_from_your_library(q, me, event)?;
    targets::is_permanent_card(&q.chars(fired.subject.object()?)).then_some(fired)
}

/// "Exile it with a croak counter on it." (CR 122.1, 400.7): the card that was put there, if it is still there.
fn exile_it_with_a_croak_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = item.subject.object() else { return Ok(()) };
    for exiled in g.exile_all(&[card]) {
        if g.obj(exiled).zone.is(ZoneKind::Exile) {
            g.add_counters(exiled, CounterKind::Croak, 1);
        }
    }
    Ok(())
}

/// "You may play lands and cast spells from among cards you own in exile with croak counters on them." (CR 601.3, 305.1): any such
/// card, whichever Grolnok exiled it (the ruling).
fn a_card_of_yours_with_a_croak_counter(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.obj(card).owner == player && q.obj(card).counters(CounterKind::Croak) > 0
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when_asked(EventMask::ATTACKS, a_frog_you_control_attacks), effects::you_mill::<3>, "Whenever a Frog you control attacks, mill three cards."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_permanent_card_reaches_your_graveyard_from_your_library),
            exile_it_with_a_croak_counter,
            "Whenever a permanent card is put into your graveyard from your library, exile it with a croak counter on it.",
        ),
    ],
    exile_casts: &[ExileCast {
        text: "Play with a croak counter",
        from: ZoneKind::Exile,
        allows: a_card_of_yours_with_a_croak_counter,
        additional: Cost::NONE,
        any_type: false,
        any_color: false,
        snow_as_any_color: false,
        lands: true,
        life_for_mana_value: false,
        instead: None,
        spell_replacement: None,
    }],
    ..oracle::GROLNOK_THE_OMNIVORE
};
