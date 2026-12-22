use cantrip_api::*;
use cantrip_mechanics::{lands, prowl, pump};
use cantrip_oracle as oracle;

/// "Whenever a Rogue you control attacks and isn't blocked" (CR 509.1h, 603.2): the attacker, a Rogue (a word of this card's text,
/// CR 612.2) its controller controls as no creature is declared blocking it, is what the ability is about.
fn a_rogue_you_control_isnt_blocked(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Unblocked { attacker, .. }
            if q.controller(*attacker) == me.controller
                && q.chars(*attacker).has_subtype(lands::word(q, me.source, lands::sub(Subtype::Rogue))) =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

fn it_gets_2_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(rogue) = item.subject.object() {
        pump(g, item.object, rogue, 2, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[prowl::way(mana("{1}{B}"), "Prowl {1}{B}")],
    abilities: &[
        triggered(
            when_asked(EventMask::UNBLOCKED, a_rogue_you_control_isnt_blocked),
            it_gets_2_1,
            "Whenever a Rogue you control attacks and isn't blocked, it gets +2/+1 until end of turn.",
        ),
    ],
    ..oracle::STINKDRINKER_BANDIT
};
