use cantrip_api::*;
use cantrip_mechanics::{suspend, triggers};
use cantrip_oracle as oracle;

/// "Creatures can't be blocked this turn": every creature, whoever controls it (CR 611.2c).
fn every_creature(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

/// The rule holds for creatures that enter after this has resolved too (the ruling, CR 611.2c).
fn creatures_cant_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{1}{U}"), "Suspend 4\u{2014}{1}{U}"),
        triggered(
            triggers::LAST_TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE,
            creatures_cant_be_blocked,
            "When the last time counter is removed from this card while it's exiled, creatures can't be blocked this turn.",
        ),
    ],
    lasting_rules: &[LastingRule { text: "Creatures can't be blocked this turn.", rule: LastingRuleKind::CantBeBlocked, applies: every_creature }],
    suspend: Some(SuspendDef { count: 4, cost: mana("{1}{U}") }),
    ..oracle::VEILING_ODDITY
};
