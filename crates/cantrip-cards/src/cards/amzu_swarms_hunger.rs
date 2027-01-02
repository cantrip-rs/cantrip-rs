use cantrip_api::*;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{effects, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

const CREATE_AN_INSECT: Question = Question::new(
    "CreateToken",
    "create a 1/1 Insect creature token with +1/+1 counters?",
    "As many as the greatest mana value among the cards that left  ·  only once each turn",
    "Create it",
    "Don't",
);

/// "Whenever one or more cards leave your graveyard" (CR 603.2c), not at all once its controller has chosen to make a token with
/// it this turn (CR 603.2h).
fn cards_leave_your_graveyard_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    triggers::cards_leave_your_graveyard(q, me, event)
}

/// "You may create a 1/1 black and green Insect creature token, then put a number of +1/+1 counters on it equal to the greatest
/// mana value among those cards. Do this only once each turn." (CR 603.2h, 608.2c, 608.2h): the cards that left, each read as it
/// last was in the graveyard. Making the token is what is done once, so declining leaves the ability able to trigger again.
fn create_an_insect_with_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.history().done_by(item) || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&CREATE_AN_INSECT))? {
        return Ok(());
    }
    g.note_done(item);
    let greatest = g.event_objects(item).iter().map(|&card| g.mana_value(card)).max().unwrap_or(0);
    let insects = tokens::create(g, item.controller, &tokens::INSECT_BLACK_GREEN, 1)?;
    g.end_sentence();
    let puts: Vec<(ObjectId, CounterKind, i32)> = insects.into_iter().map(|token| (token, CounterKind::PlusOne, greatest as i32)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Insect) }>,
        statics::have_menace,
        "Other Insects you control have menace.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, cards_leave_your_graveyard_unless_done),
        create_an_insect_with_counters,
        "Whenever one or more cards leave your graveyard, you may create a 1/1 black and green Insect creature token, then put a number of +1/+1 counters on it equal to the greatest mana value among those cards. Do this only once each turn.",
    )
    .once_per_batch()],
    ..oracle::AMZU_SWARMS_HUNGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT_BLACK_GREEN];
