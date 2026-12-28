use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has intimidate as long as its controller controls no other creatures" (CR 613.1f, 611.3a) as a static
/// ability's `StaticDef::affects`: the enchanted creature, while no other creature is on the battlefield under its controller's
/// control. Judged as the layers compute each object, so it turns on and off as creatures come and go.
fn enchanted_while_its_controller_controls_no_other_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far)
        && !q
            .state()
            .battlefield()
            .iter()
            .any(|&id| id != affected && q.controller(id) == q.controller(affected) && q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 1>, "Enchanted creature gets +2/+1."),
        static_ability(
            Layer::Ability,
            enchanted_while_its_controller_controls_no_other_creatures,
            statics::have_intimidate,
            "Enchanted creature has intimidate as long as its controller controls no other creatures.",
        ),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::PREDATORS_GAMBIT
};
