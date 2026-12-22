use cantrip_api::*;
use cantrip_mechanics::{effects, soulbond, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its pairing, made when either creature enters.
    abilities: &soulbond::SOULBOND,
    // The ability each creature of the pair has (CR 613.1f, 113.6): its own tap ability, so it can be activated only by a creature
    // that has been under its controller's control since their most recent turn began (CR 302.6). Target player mills two cards
    // (CR 701.17a); the target is checked as it resolves (CR 608.2b).
    delayed: &[ability(TAP, effects::target_player_mills::<2>, "{T}: Target player mills two cards.").targets(&[targets::PLAYER])],
    // "As long as Stern Mentor is paired with another creature, each of those creatures has ..." (CR 702.95b pairs them; CR 613.1f, layer 6).
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Stern Mentor is paired with another creature, each of those creatures has \"{T}: Target player mills two cards.\"",
    )],
    ..oracle::STERN_MENTOR
};
