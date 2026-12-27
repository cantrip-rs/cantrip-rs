use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, your_creatures};
use cantrip_oracle as oracle;

/// "Each creature you control can block an additional creature each combat" (CR 509.1a), as a `CardDef::additional_blocks`
/// entry: the rule is the enchantment's, not an ability given to the creature (CR 113.1a), so a creature that loses its
/// abilities still blocks one more. Only creatures are asked how many attackers they block, and "you" is whoever controls
/// the enchantment now (CR 109.5). Each copy adds its own one (the card's ruling).
fn each_creature_you_control_can_block_an_additional_creature(q: &dyn Query, source: ObjectId, blocker: ObjectId) -> u32 {
    u32::from(q.controller(source) == q.controller(blocker))
}

pub static CARD: CardDef = CardDef {
    // "Creatures you control have vigilance." (CR 613.1f, 702.20).
    statics: &[static_ability(Layer::Ability, your_creatures, have_vigilance, "Creatures you control have vigilance.")],
    additional_blocks: &[each_creature_you_control_can_block_an_additional_creature],
    ..oracle::BRAVE_THE_SANDS
};
