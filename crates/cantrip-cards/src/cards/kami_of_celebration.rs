use cantrip_api::*;
use cantrip_mechanics::modified::is_modified;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a modified creature you control attacks" (CR 508.3a, 700.9): a creature its controller controls, modified as it is
/// declared an attacker (a counter on it, an Equipment attached, or an Aura its controller controls). Only Kami of Celebration
/// prints it, so it is written here; the modified test is `modified::is_modified`.
fn modified_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && is_modified(q, *attacker) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, modified_creature_you_control_attacks),
            library::exile_top_card_play_this_turn,
            "Whenever a modified creature you control attacks, exile the top card of your library. You may play that card this turn. (Equipment, Auras you control, and counters are modifications.)",
        ),
        triggered(
            triggers::YOU_CAST_A_SPELL_FROM_EXILE,
            effects::plus_one_counter_on_target,
            "Whenever you cast a spell from exile, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::KAMI_OF_CELEBRATION
};
