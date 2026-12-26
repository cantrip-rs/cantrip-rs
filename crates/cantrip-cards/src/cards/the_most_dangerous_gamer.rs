use cantrip_api::*;
use cantrip_mechanics::{attractions, effects, targets, triggers::THIS_ENTERS_OR_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever you open an Attraction" (CR 701.51c): the top card of your Attraction deck was put onto the
/// battlefield, whatever told you to open it. Only its owner opens a card of an Attraction deck.
fn you_open_an_attraction(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { from, to, .. } if *from == Zone::attraction_deck(me.controller) && *to == Zone::BATTLEFIELD => Fired::PLAIN,
        _ => None,
    }
}

/// "Whenever you claim the prize of an Attraction" (CR 702.159b).
fn you_claim_a_prize(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::PrizeClaimed { player, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS_OR_ATTACKS, attractions::open_an_attraction, "Whenever The Most Dangerous Gamer enters or attacks, open an Attraction."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, you_open_an_attraction),
            effects::plus_one_counter_on_this,
            "Whenever you open an Attraction, put a +1/+1 counter on The Most Dangerous Gamer.",
        ),
        triggered(
            when_asked(EventMask::PRIZE_CLAIMED, you_claim_a_prize),
            effects::destroy_first_target,
            "Whenever you claim the prize of an Attraction, destroy target permanent.",
        )
        .targets(&[targets::PERMANENT]),
    ],
    ..oracle::THE_MOST_DANGEROUS_GAMER
};
