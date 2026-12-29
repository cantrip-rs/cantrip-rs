use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Permanents your opponents control lose hexproof, indestructible, protection, shroud, and ward until end of turn" (CR 613.1f): those
/// they control as this resolves, and only those (CR 611.2c). Hexproof is every "hexproof from [quality]" too (CR 702.11e), and what a
/// permanent is given afterwards it has (CR 613.7, the ruling).
fn opponents_permanents_lose_their_defenses(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let keywords = Keywords::of(&[Keyword::Hexproof, Keyword::Indestructible, Keyword::Shroud]);
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let permanents: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| opponents.contains(&g.controller(id))).collect();
    instruction(g, |g| {
        for permanent in permanents {
            for lost in [EffectKind::LoseKeywords(keywords), EffectKind::LoseProtection, EffectKind::LoseWard] {
                g.add_effect(item.object, permanent, lost, Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

/// "Whenever a creature an opponent controls becomes the target of a spell or ability you control" (CR 115.1, 603.2c): each such
/// creature on the battlefield is its own event, and the ability is about it.
fn an_opponents_creature_becomes_your_target(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, .. }
            if *controller == me.controller
                && targets::permanent(q, *t)
                && q.state().opponents(me.controller).any(|p| p == q.controller(*t))
                && q.chars(*t).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

/// "Put a bounty counter on that creature" (CR 122.1): none once it has left the battlefield (CR 400.7).
fn put_a_bounty_counter_on_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object().filter(|&id| targets::permanent(g, id)) {
        g.add_counters(creature, CounterKind::Bounty, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}"),
            opponents_permanents_lose_their_defenses,
            "{1}: Permanents your opponents control lose hexproof, indestructible, protection, shroud, and ward until end of turn.",
        ),
        triggered(
            when_asked(EventMask::BECAME_TARGET, an_opponents_creature_becomes_your_target),
            put_a_bounty_counter_on_it,
            "Whenever a creature an opponent controls becomes the target of a spell or ability you control, put a bounty counter on that creature.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_with_counter_dies::<{ CounterKind::Bounty as usize }>),
            effects::two_plus_one_counters_on_this,
            "Whenever a creature with a bounty counter on it dies, put two +1/+1 counters on Shay Cormac.",
        ),
    ],
    ..oracle::SHAY_CORMAC
};
