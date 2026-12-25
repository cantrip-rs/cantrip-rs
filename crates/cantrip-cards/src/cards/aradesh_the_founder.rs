use cantrip_api::*;
use cantrip_mechanics::{effects, enlist, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature you control attacks, if it enlisted a creature this combat" (CR 508.1m, 603.4, 702.154c): about that
/// creature. Its enlist cost is paid as attackers are declared (CR 702.154b), in the same event as the attack, so the payment is
/// what a trigger can see - one for an attacking creature with one enlist ability.
fn a_creature_you_control_attacks_having_enlisted(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::PaidToAttack { attacker, option: AttackOption::Enlist, .. } = *event else { return None };
    let attacks = q.state().attackers.iter().any(|a| a.id == attacker) && q.controller(attacker) == me.controller;
    if attacks { Fired::about(Target::Object(attacker)) } else { None }
}

/// "The creature that attacked gains double strike until end of turn. If that creature's power is 4 or greater, draw a card."
/// (CR 608.2c, 611.2c): its power is read as the ability resolves, or as it last was on the battlefield (CR 608.2h). What the
/// creature did this combat can't change, so the intervening "if" needs no second look (CR 603.4).
fn gains_double_strike_then_draw_if_power_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::DoubleStrike);
    if targets::power_or_last_known(g, creature) >= 4 {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        enlist::ENLIST,
        triggered(
            when_asked(EventMask::PAID_TO_ATTACK, a_creature_you_control_attacks_having_enlisted),
            gains_double_strike_then_draw_if_power_four,
            "Whenever a creature you control attacks, if it enlisted a creature this combat, the creature that attacked gains double strike until end of turn. If that creature's power is 4 or greater, draw a card.",
        ),
    ],
    ..oracle::ARADESH_THE_FOUNDER
};
