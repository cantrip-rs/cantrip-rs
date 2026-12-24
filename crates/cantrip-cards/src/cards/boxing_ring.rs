use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target creature you don't control with the same mana value" (CR 115.1, 202.3): the same as the creature that entered has, or
/// last had if it has left the battlefield (CR 608.2h).
fn creature_you_dont_control_with_its_mana_value(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let (Target::Object(id), Target::Object(entered)) = (t, q.event_subject()) else { return false };
    (targets::CREATURE_YOU_DONT_CONTROL.filter)(q, asker, t) && q.mana_value(id) == q.mana_value(entered)
}

/// "It fights ..." (CR 701.14a): the creature that entered fights the target, if one was chosen and is still legal. Nothing
/// happens unless both are still creatures on the battlefield (CR 701.14b).
fn it_fights_the_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let (Target::Object(it), Some(prey)) = (item.subject, targets::object(g, item, 0)) {
        g.fight(it, prey);
    }
    Ok(())
}

/// "If you control a creature that fought this turn" (CR 602.5b): a creature on the battlefield under your control now, whoever
/// controlled it when it fought and whatever had it fight. One that fought and left is a new object (CR 400.7).
fn you_control_a_creature_that_fought_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.history().select(EventQuery::kind(EventMask::FOUGHT).this_turn()).any(|r| {
        matches!(r.event, Event::Fought { creature, .. } if (targets::CREATURE_YOU_CONTROL.filter)(q, asker, Target::Object(creature)))
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_YOU_CONTROL_ENTERS,
            it_fights_the_target,
            "Whenever a creature you control enters, it fights up to one target creature you don't control with the same mana value.",
        )
        .targets(&[target(creature_you_dont_control_with_its_mana_value).optional()]),
        ability(TAP, tokens::create_a_treasure, "{T}: Create a Treasure token. Activate only if you control a creature that fought this turn.")
            .condition(you_control_a_creature_that_fought_this_turn),
    ],
    ..oracle::BOXING_RING
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
