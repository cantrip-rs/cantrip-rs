use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, pump, targets};
use cantrip_oracle as oracle;

/// "Whenever Storm attacks, until end of turn, another target attacking creature gains flying and gets +X/+0, where X is Storm's
/// power." (CR 611.2a, 608.2h, 608.2b, 115.1, 702.9): one instruction on the target, X worked out once as the ability resolves from
/// Storm's power then, or as it last was on the battlefield if she has left (CR 113.7a); a negative power gives zero (CR 107.1b).
/// Nothing happens if the target is no longer a legal target (CR 608.2b).
fn target_attacker_gains_flying_and_gets_plus_x_plus_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = targets::power_or_last_known(g, item.object).max(0);
    instruction(g, |g| {
        pump(g, item.object, creature, x, 0);
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Flying);
    });
    Ok(())
}

/// "Whenever a creature with flying attacks you" (CR 508.1, 603.2c): each flying creature declared as an attacker of this ability's
/// controller, the player rather than a planeswalker, is the ability's object, so a creature attacking a planeswalker does not count.
fn flying_creature_attacks_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, defender: Target::Player(p), .. } if *p == me.controller && targets::has_flying_creature(q, *attacker) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Storm deals damage equal to her power to that creature" (CR 120.3, 113.7a, 608.2h): the flier is the event's object, dealt damage
/// from Storm as the ability resolves, her power then or as it last was if she has left. A creature that has left the battlefield is not
/// dealt damage.
fn storm_deals_her_power_to_that_flier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(g, item.object).max(0) as u32;
    g.damage(item.object, item.subject, power);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            target_attacker_gains_flying_and_gets_plus_x_plus_0,
            "Whenever Storm attacks, until end of turn, another target attacking creature gains flying and gets +X/+0, where X is Storm's power.",
        )
        .targets(&[targets::ANOTHER_ATTACKING_CREATURE]),
        triggered(
            when_asked(EventMask::ATTACKS, flying_creature_attacks_you),
            storm_deals_her_power_to_that_flier,
            "Whenever a creature with flying attacks you, Storm deals damage equal to her power to that creature.",
        ),
    ],
    ..oracle::STORM_QUEEN_OF_WAKANDA
};
