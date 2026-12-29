use cantrip_api::*;
use cantrip_mechanics::{commander, effects, lands, pump, targets, trample_until_end_of_turn, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new(
    "PayForArahbo",
    "pay {cost} to give {subject} trample and +X/+X, where X is its power?",
    "",
    "Pay {cost}",
    "Don't pay",
);

/// "Whenever another Cat you control attacks" (CR 508.1m, 612.2): a Cat declared as an attacker, not Arahbo, the ability being about
/// it. One put onto the battlefield attacking was never declared (CR 508.4).
fn another_cat_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. }
            if *attacker != me.source
                && q.controller(*attacker) == me.controller
                && q.chars(*attacker).has_subtype(q.words(me.source).subtype(Subtype::Cat)) =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "You may pay {1}{G}{W}. If you do, it gains trample and gets +X/+X until end of turn, where X is its power." (CR 118.12, 608.2h,
/// 613.6, 107.1b): paid once as the ability resolves; X is the Cat's power then, read once, negative as 0. A Cat that has left the
/// battlefield gets nothing (CR 400.7), and the payment is still offered.
fn may_pay_to_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(cat) = item.subject else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, item.controller), cat, cost("{1}{G}{W}"), &PAY)? {
        return Ok(());
    }
    let x = targets::power_or_last_known(g, cat).max(0);
    instruction(g, |g| {
        if g.is_on_battlefield(cat) && g.obj(cat).became.is_none() {
            trample_until_end_of_turn(g, item.object, cat);
        }
        pump(g, item.object, cat, x, x);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::target_creature_gets::<3, 3>,
            "Eminence \u{2014} At the beginning of combat on your turn, if Arahbo is in the command zone or on the battlefield, another target Cat you control gets +3/+3 until end of turn.",
        )
        .targets(&[target(targets::another_permanent_of_subtype_you_control::<{ lands::sub(Subtype::Cat) }>)])
        .condition(commander::in_the_command_zone_or_on_the_battlefield)
        .functions_in(ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield])),
        triggered(
            when_asked(EventMask::ATTACKS, another_cat_you_control_attacks),
            may_pay_to_grow,
            "Whenever another Cat you control attacks, you may pay {1}{G}{W}. If you do, it gains trample and gets +X/+X until end of turn, where X is its power.",
        ),
    ],
    ..oracle::ARAHBO_ROAR_OF_THE_WORLD
};
