use cantrip_api::*;
use cantrip_mechanics::{double, effects, fight, lasting_rules, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question =
    Question::new("Pay", "pay {cost} to double target creature's power?", "It must be blocked this combat if able", "Pay {cost}", "Don't pay");

/// "Whenever one or more creatures you control fight or become blocked" (CR 603.2c, 701.14a, 509.1h): one ability with two trigger
/// events, triggering once for each fight and once for each declaration of blockers.
fn creature_you_control_fights_or_becomes_blocked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    fight::creature_you_control_fights(q, me, event).or_else(|| triggers::creature_you_control_becomes_blocked(q, me, event))
}

/// "You may pay {2}{R/G}. If you do, double target creature's power until end of turn. That creature must be blocked this combat if able."
/// (CR 118.12, 701.10b-c, 509.1c): paid as the ability resolves, only while the target is legal; the bonus is fixed there, and the
/// requirement names that one creature until the combat phase ends.
fn may_pay_to_double(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{2}{R/G}"), &PAY)? {
        g.end_sentence();
        double::power(g, item.object, creature);
        g.end_sentence();
        g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfCombat);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask(EventMask::FOUGHT.0 | EventMask::BECAME_BLOCKED.0), creature_you_control_fights_or_becomes_blocked),
            |g, item| effects::draw(g, item, 1),
            "Whenever one or more creatures you control fight or become blocked, draw a card.",
        )
        .once_per_batch(),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            may_pay_to_double,
            "At the beginning of combat on your turn, you may pay {2}{R/G}. If you do, double target creature's power until end of turn. That creature must be blocked this combat if able.",
        )
        .targets(&[targets::CREATURE]),
    ],
    lasting_rules: &[LastingRule {
        text: "That creature must be blocked this combat if able.",
        rule: LastingRuleKind::MustBeBlocked,
        applies: lasting_rules::the_object_named,
    }],
    ..oracle::NEYITH_OF_THE_DIRE_HUNT
};
