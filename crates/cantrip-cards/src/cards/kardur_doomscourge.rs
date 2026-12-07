use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "creatures your opponents control": the creatures Kardur's controller does not control, read as attackers are declared (CR
/// 611.2c), so one that arrives later or changes hands is judged as it then is (the rulings).
fn creatures_your_opponents_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) != asker.controller
}

/// "Until your next turn, creatures your opponents control attack each combat if able and attack a player other than you if
/// able." (CR 508.1d, 611.2c): a rule about an open set, with goad's requirements but no creature goaded (the rulings).
fn must_attack_a_player_other_than_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::None, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

/// "Whenever an attacking creature dies" (CR 700.4, 603.10a): the shared "a creature dies" (`triggers::creature_dies`) of one
/// that was attacking (CR 506.3) as it last was on the battlefield, whoever controlled it.
fn attacking_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_dies(q, me.source, event)?;
    match event {
        Event::ZoneChange { old, .. } if q.was_attacking(*old) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            must_attack_a_player_other_than_you,
            "When Kardur enters, until your next turn, creatures your opponents control attack each combat if able and attack a player other than you if able.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, attacking_creature_dies),
            effects::each_opponent_loses_1_life_you_gain_1,
            "Whenever an attacking creature dies, each opponent loses 1 life and you gain 1 life.",
        ),
    ],
    lasting_rules: &[LastingRule {
        text: "Until your next turn, creatures your opponents control attack each combat if able and attack a player other than you if able.",
        rule: LastingRuleKind::MustAttackPlayerOtherThanYou,
        applies: creatures_your_opponents_control,
    }],
    ..oracle::KARDUR_DOOMSCOURGE
};
