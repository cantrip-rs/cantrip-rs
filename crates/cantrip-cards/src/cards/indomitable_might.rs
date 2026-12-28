use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics::plus_pt, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature's controller may have it assign its combat damage as though it weren't blocked." (CR 510.1c, 609.4):
/// the permanent this Aura is attached to; the creature's controller, not this Aura's, chooses as its damage is assigned.
fn enchanted_creature(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    q.attached_to(asker.source) == Some(creature)
}

/// Flash is a core keyword.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<3, 3>, "Enchanted creature gets +3/+3.")],
    damage_as_though_unblocked: &[enchanted_creature],
    ..oracle::INDOMITABLE_MIGHT
};
