use cantrip_api::*;
use cantrip_mechanics::hand;
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "Pay",
    "pay {cost} to put a creature card from your hand onto the battlefield tapped and attacking?",
    "Its mana value must be less than the attacking creature's",
    "Pay {cost}",
    "Don't pay",
);

/// "Whenever a creature you control attacks or enters attacking" (CR 508.3a, 508.4, 603.6a): each creature declared as an
/// attacker, and each put onto the battlefield attacking, which was never declared. The trigger is about that creature.
fn a_creature_you_control_attacks_or_enters_attacking(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let creature = match event {
        Event::Attacks { attacker, .. } => *attacker,
        Event::ZoneChange { new, to, .. } if to.is(ZoneKind::Battlefield) && q.is_attacking(*new) => *new,
        _ => return None,
    };
    if q.controller(creature) == me.controller { Fired::about(Target::Object(creature)) } else { None }
}

/// "You may pay {1}{R}. If you do, you may put a creature card with mana value less than that creature's mana value from your
/// hand onto the battlefield tapped and attacking" (CR 118.12, 202.3, 508.4): the creature's mana value now, or as it last was
/// on the battlefield if it has left (CR 608.2h, ruling 2023-05-12). The card put there enters attacking, so this triggers again.
fn pay_to_put_a_lesser_creature_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{R}"), &PAY)? {
        return Ok(());
    }
    let limit = g.mana_value(creature);
    hand::may_put_onto_battlefield_attacking(g, item.controller, item.object, |g, card| {
        g.chars(card).is(CardType::Creature) && g.mana_value(card) < limit
    })?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ATTACKS.0 | EventMask::ZONE_CHANGE.0), a_creature_you_control_attacks_or_enters_attacking),
        pay_to_put_a_lesser_creature_attacking,
        "Whenever a creature you control attacks or enters attacking, you may pay {1}{R}. If you do, you may put a creature card with mana value less than that creature's mana value from your hand onto the battlefield tapped and attacking.",
    )],
    ..oracle::ARNI_METALBROW
};
