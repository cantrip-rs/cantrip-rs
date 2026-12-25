use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with power 2 or less attacks" (CR 508.3a, 603.2): its power as it is declared an attacker.
fn small_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && targets::power_or_last_known(q, *attacker) <= 2 => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "Whenever a creature with power 4 or greater attacks you" (CR 508.3a, 603.2): you, the player, and not a planeswalker you control.
fn big_creature_attacks_you(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_attacks_you(q, me, event)
        .filter(|fired| fired.subject.object().is_some_and(|attacker| targets::power_or_last_known(q, attacker) >= 4))
}

/// "Its controller loses 2 life and you gain 2 life" (CR 119.3, 608.2h): the attacker's controller now, or its last one once it is gone.
fn its_controller_loses_2_and_you_gain_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(attacker) = item.subject {
        let controller = g.controller(attacker);
        g.lose_life(controller, 2);
    }
    g.gain_life(item.controller, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, small_creature_you_control_attacks),
            effects::subject_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Skulk]).0 }>,
            "Whenever a creature you control with power 2 or less attacks, it gains skulk until end of turn. (It can't be blocked by creatures with greater power.)",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, big_creature_attacks_you),
            its_controller_loses_2_and_you_gain_2,
            "Whenever a creature with power 4 or greater attacks you, its controller loses 2 life and you gain 2 life.",
        ),
    ],
    ..oracle::MACCREADY_LAMPLIGHT_MAYOR
};
