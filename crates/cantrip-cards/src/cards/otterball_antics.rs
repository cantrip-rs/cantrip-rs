use cantrip_api::*;
use cantrip_mechanics::{cast_from_outside_your_hand, flashback, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 blue and red Otter creature token with prowess. If this spell was cast from anywhere other than your hand,
/// put a +1/+1 counter on that creature." Where it was cast from is the zone recorded on the spell (CR 601.2a), and "your hand" is
/// its controller's own (CR 109.5, 400.3, `cast_from_outside_your_hand`): every other place (a graveyard by flashback, a card of
/// another player's hand, or its owner's hand when another player has taken the spell over since) is "anywhere other". A copy was
/// never cast (CR 707.10), so it was cast from nowhere and gets no counter.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let otters = tokens::create(g, item.controller, &tokens::OTTER, 1)?;
    g.end_sentence();
    if cast_from_outside_your_hand(g, item.object, item.controller) {
        for otter in otters {
            g.add_counters(otter, CounterKind::PlusOne, 1);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ways: &[flashback::way(cost("{3}{U}"), "Flashback {3}{U}")],
    ..oracle::OTTERBALL_ANTICS
};

pub static EXTRA: &[&CardDef] = &[&tokens::OTTER];
