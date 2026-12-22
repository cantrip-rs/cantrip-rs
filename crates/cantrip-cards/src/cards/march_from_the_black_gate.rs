use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters and whenever an Army you control attacks" (CR 603.2c, 603.6a, 508.3a): one ability with two
/// conditions, triggering once for each attacking Army. "Army" is a word of the card's text (CR 612.2).
fn this_enters_or_your_army_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::this_enters(q, me.source, event).or_else(|| {
        triggers::creature_you_control_attacks(q, me, event).filter(|fired| {
            matches!(fired.subject, Target::Object(attacker) if q.chars(attacker).has_subtype(q.words(me.source).subtype(Subtype::Army)))
        })
    })
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask(EventMask::ZONE_CHANGE.0 | EventMask::ATTACKS.0), this_enters_or_your_army_attacks),
        amass_orcs::<1>,
        "When this enchantment enters and whenever an Army you control attacks, amass Orcs 1.",
    )],
    ..oracle::MARCH_FROM_THE_BLACK_GATE
};
