use cantrip_api::*;
use cantrip_mechanics::{effects, partner_with, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Timin, Youthful Geist",
            "Partner with Timin, Youthful Geist (When this creature enters, target player may put Timin into their hand from their library, then shuffle.)"
        ),
        triggered(
            when_asked(EventMask::TAPPED, triggers::opponents_creature_becomes_tapped_other_than_as_a_declared_attacker),
            effects::plus_one_counter_on_this,
            "Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an attacker, put a +1/+1 counter on Rhoda.",
        ),
    ],
    ..oracle::RHODA_GEIST_AVENGER
};
