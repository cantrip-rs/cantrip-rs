use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "As long as enchanted creature has vigilance, it assigns combat damage equal to its toughness rather than its power."
/// (CR 510.1a, 702.20): asked of the creature this Aura is attached to, with the vigilance it has now; its power is unchanged
/// (the ruling).
fn enchanted_creature_with_vigilance(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    attach::attached_to_it(q, asker, creature) && q.chars(creature).keywords.has(Keyword::Vigilance)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1.")],
    damage_by_toughness: &[enchanted_creature_with_vigilance],
    enchant: Some(targets::CREATURE),
    ..oracle::SOLID_FOOTING
};
