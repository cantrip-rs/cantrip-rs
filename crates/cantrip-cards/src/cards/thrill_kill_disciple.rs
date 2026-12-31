use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::SQUAD, triggers::THIS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Squad\u{2014}{1}, Discard a card." (CR 702.157a): paid any number of times, a card discarded for each.
    kicker: multikicker_cost(cost("{1}").and(discard_cards(1))),
    abilities: &[SQUAD, triggered(THIS_DIES, tokens::create_a_junk_token, "When this creature dies, create a Junk token.")],
    ..oracle::THRILL_KILL_DISCIPLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];
