use cantrip_api::*;
use cantrip_mechanics::{effects, soulbond, statics, triggers::this_dies};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Soulbond (CR 702.95a): its pairing, made when either creature enters.
    abilities: &soulbond::SOULBOND,
    // The ability each creature of the pair has (CR 613.1f, 113.6): its death draws cards equal to its power, which is 1 for
    // Doom Weaver even though its toughness is 8.
    delayed: &[triggered(
        when(EventMask::ZONE_CHANGE, this_dies),
        effects::draw_cards_equal_to_this_power,
        "When this creature dies, draw cards equal to its power.",
    )],
    // "As long as Doom Weaver is paired with another creature, each of those creatures has ..." (CR 702.95b pairs them; CR 613.1f,
    // layer 6). Reach is printed and is a keyword of the card, not granted.
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Doom Weaver is paired with another creature, each of those creatures has \"When this creature dies, draw cards equal to its power.\"",
    )],
    ..oracle::DOOM_WEAVER
};
