use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another legendary creature you control enters" (CR 603.6a): the legendary creature entering under your control
/// (`triggers::legendary_creature_you_control_enters`), but not Legolas itself, which is legendary too.
fn another_legendary_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, .. } if *new != me.source => triggers::legendary_creature_you_control_enters(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    // "Legolas can't be blocked by creatures with power 2 or less" (CR 509.1b): checked as blockers are declared, with the
    // power the blocker has then.
    keywords: Keywords::of(&[Keyword::Reach, Keyword::CantBeBlockedByPowerTwoOrLess]),
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_legendary_creature_you_control_enters),
            effects::plus_one_counter_on_this,
            "Whenever another legendary creature you control enters, put a +1/+1 counter on Legolas.",
        ),
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, |g, item| effects::draw(g, item, 1), "Whenever Legolas deals combat damage to a player, draw a card."),
    ],
    ..oracle::LEGOLAS_GREENLEAF
};
