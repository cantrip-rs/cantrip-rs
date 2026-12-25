use cantrip_api::*;
use cantrip_mechanics::{escape, haste_until_end_of_turn, history, pump};
use cantrip_oracle as oracle;

/// "If you cast it from anywhere other than your hand" (CR 601.2a, 603.4): the entering permanent was cast by `player` from a zone
/// other than their own hand (`history::from_your_hand`: another player's hand, which Sen Triplets lets them cast from, is not
/// theirs). `history::cast_of` finds the spell the permanent became.
fn cast_from_outside_your_hand(q: &dyn Query, creature: ObjectId, player: PlayerId) -> bool {
    history::cast_of(q, creature).is_some_and(|c| c.player == player && !history::from_your_hand(q, &c, player))
}

/// Alex Wilder or another creature you control enters (CR 603.2, 603.6a): the entering permanent is the trigger's subject. Alex
/// counts whatever they enter as; only "another" must be a creature.
fn alex_or_your_creature_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    if !to.is(ZoneKind::Battlefield) {
        return None;
    }
    if q.controller(*new) == me.controller && (*new == me.source || q.chars(*new).is(CardType::Creature)) && cast_from_outside_your_hand(q, *new, me.controller) {
        Fired::about(Target::Object(*new))
    } else {
        None
    }
}

/// "It gets +2/+0 and gains haste until end of turn", if the intervening "if" still holds as it resolves (CR 603.4).
fn it_gets_plus_two_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let still_cast_from_outside_hand = {
        let q: &dyn Query = g;
        cast_from_outside_your_hand(q, creature, item.controller)
    };
    if still_cast_from_outside_hand {
        // One instruction: "gets +2/+0 and gains haste" is one sentence whose two continuous effects are judged together.
        g.one_instruction(&mut |g| {
            pump(g, item.object, creature, 2, 0);
            haste_until_end_of_turn(g, item.object, creature);
            Ok(())
        })?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, alex_or_your_creature_enters),
        it_gets_plus_two_and_haste,
        "Whenever Alex Wilder or another creature you control enters, if you cast it from anywhere other than your hand, it gets +2/+0 and gains haste until end of turn.",
    )],
    ways: &[escape::way(mana("{2}{R}"), 3, "Escape—{2}{R}, Exile three other cards from your graveyard")],
    ..oracle::ALEX_WILDER_RUNAWAY
};
