use cantrip_api::*;
use cantrip_mechanics::{effects, protection, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Enchant creature" (CR 303.4a), "When this Aura enters, draw a card." (CR 603.6a) and "Enchanted creature has protection from
/// creatures." (CR 702.16a): the protection is `enchanted_from_creatures`, the draw is the Aura's enters trigger.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this Aura enters, draw a card.")],
    statics: &[protection::enchanted_from_creatures("Enchanted creature has protection from creatures.")],
    ..oracle::UNQUESTIONED_AUTHORITY
};
