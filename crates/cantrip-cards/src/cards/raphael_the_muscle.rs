use cantrip_api::*;
use cantrip_mechanics::tokens::{self, MUTAGEN};
use cantrip_mechanics::{replacements, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control with counters on them would deal" damage (CR 614.1a, 120.3): the source is a creature the ability's
/// controller controls with a counter of any kind on it, judged as the damage would be dealt, or as it last existed if it has left
/// the battlefield (CR 608.2h). To any recipient, combat damage or not.
fn creature_you_control_with_counters_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(
        proposal,
        Proposal::Damage(d) if q.controller(d.source) == asker.controller && q.chars(d.source).is(CardType::Creature) && q.obj(d.source).has_counters()
    )
}

/// "Partner—Character select" (CR 702.124) only lets a deck have two commanders: it does nothing in play.
pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        creature_you_control_with_counters_would_deal_damage,
        replacements::double_that_damage,
        "Double all damage that creatures you control with counters on them would deal.",
    )],
    abilities: &[triggered(triggers::THIS_ENTERS, tokens::create_mutagen, "When Raphael enters, create a Mutagen token.")],
    ..oracle::RAPHAEL_THE_MUSCLE
};

pub static EXTRA: &[&CardDef] = &[&MUTAGEN];
