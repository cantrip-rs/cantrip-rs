use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs_and_when_you_do;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target nonlegendary creature an opponent controls with power less than or equal to the amassed Army's power" (CR 115.1, 205.4a,
/// 701.47c): the Army is the reflexive ability's subject, its power read as the target is chosen and again as the ability resolves
/// (CR 608.2b), as it last was if it has left the battlefield (CR 608.2h).
fn nonlegendary_opposing_creature_the_army_outmatches(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::NONLEGENDARY_CREATURE.filter)(q, asker, t)
        && (targets::CREATURE_AN_OPPONENT_CONTROLS.filter)(q, asker, t)
        && matches!((t, q.event_subject()), (Target::Object(id), Target::Object(army))
            if targets::power_or_last_known(q, id) <= targets::power_or_last_known(q, army))
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| amass_orcs_and_when_you_do::<2>(g, item, &CARD),
        "When Grishnákh enters, amass Orcs 2. When you do, until end of turn, gain control of target nonlegendary creature an opponent controls with power less than or equal to the amassed Army's power. Untap that creature. It gains haste until end of turn.",
    )],
    delayed: &[delayed_trigger(
        |g, item| {
            effects::gain_control_untap_haste(g, item);
            Ok(())
        },
        "When you do, until end of turn, gain control of target nonlegendary creature an opponent controls with power less than or equal to the amassed Army's power. Untap that creature. It gains haste until end of turn.",
    )
    .targets(&[target(nonlegendary_opposing_creature_the_army_outmatches)])],
    ..oracle::GRISHN_KH_BRASH_INSTIGATOR
};
