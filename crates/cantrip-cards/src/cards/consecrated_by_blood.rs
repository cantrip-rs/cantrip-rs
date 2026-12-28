use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::{grant_delayed_ability, have_flying, plus_pt};
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

const ENCHANTED: &str = "Enchanted creature gets +2/+2 and has flying and \"Sacrifice two other creatures: Regenerate this creature.\"";

/// "Has flying and '[the regeneration ability]'", both in the one layer (CR 613.1f).
fn has_flying_and_the_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    have_flying(view, source, chars);
    grant_delayed_ability(view, source, chars);
}

/// "Enchanted creature gets +2/+2 and has flying and 'Sacrifice two other creatures: Regenerate this creature.'" (CR 613.1f, 613.4c,
/// 113.10): one effect in two layers. The ability is the creature's: its controller activates it and sacrifices two creatures other
/// than it (CR 701.21a), and it regenerates the creature that has it (CR 701.19a).
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[ability(
        sacrifice(2, targets::filters::another_creature),
        regenerate::this_effect,
        "Sacrifice two other creatures: Regenerate this creature.",
    )],
    statics: &[
        static_ability(Layer::Ability, attached_object, has_flying_and_the_ability, ENCHANTED),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, ENCHANTED).continues(),
    ],
    ..oracle::CONSECRATED_BY_BLOOD
};
