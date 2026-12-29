use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Whenever a creature token leaves the battlefield" (CR 603.10a), looked back on: any player's, a creature as it last was
/// there, wherever it went (the ruling). Several at once are one trigger each.
fn creature_token_leaves(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield) && q.obj(*old).token && q.chars(*old).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_token_leaves),
            effects::plus_one_counter_on_this,
            "Whenever a creature token leaves the battlefield, put a +1/+1 counter on this creature.",
        ),
        ability(
            cost("{2}{W}").and(remove_counters(CounterKind::PlusOne, 1)),
            tokens::create_white_flying_spirits::<2>,
            "{2}{W}, Remove a +1/+1 counter from this creature: Create two 1/1 white Spirit creature tokens with flying.",
        ),
    ],
    ..oracle::TWILIGHT_DROVER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
