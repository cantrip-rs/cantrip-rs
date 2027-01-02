use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "If this creature would untap during your untap step" (CR 502.3, 614.1a): "your" is the creature's controller's, who has the ability.
/// An untap by an effect or in another player's untap step is none.
fn would_untap_during_your_untap_step(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Untap(u) if u.permanent == asker.source && u.untap_step == Some(asker.controller))
}

/// "... remove a +1/+1 counter from it instead. If you do, untap it.": it untaps only for a counter that comes off it, one for each
/// such ability it has (CR 616.1), and with none left it stays tapped.
fn remove_a_counter_to_untap(q: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Untap(u) = proposal {
        let removed = &mut u.remove[CounterKind::PlusOne as usize];
        if q.obj(u.permanent).counters(CounterKind::PlusOne) > *removed {
            *removed += 1;
        } else {
            u.untaps = false;
        }
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::THIS_ENTERS, attach::tap_enchanted, "When this Aura enters, tap enchanted creature.")],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"If this creature would untap during your untap step, remove a +1/+1 counter from it instead. If you do, untap it.\" (Otherwise, it doesn't untap.)",
    )],
    delayed: &[given_replacement(
        replacement(
            ReplacementKind::Untap,
            would_untap_during_your_untap_step,
            remove_a_counter_to_untap,
            "removes a +1/+1 counter from this creature to untap it",
        ),
        "If this creature would untap during your untap step, remove a +1/+1 counter from it instead. If you do, untap it.",
    )],
    ..oracle::BEWITCHING_LEECHCRAFT
};
