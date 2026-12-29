use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "As long as enchanted permanent is a creature" (CR 604.1, 613.1d): the permanent this Aura enchants, once it is a creature
/// after the layers before this one.
fn enchanted_permanent_if_creature(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far) && so_far.is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::ARTIFACT_OR_CREATURE),
    statics: &[
        static_ability(
            Layer::PtModify,
            enchanted_permanent_if_creature,
            statics::plus_pt::<-1, -1>,
            "As long as enchanted permanent is a creature, it gets -1/-1 and can't block.",
        ),
        static_ability(
            Layer::Ability,
            attach::attached_object,
            statics::grant_delayed_ability,
            "Enchanted permanent has \"At the beginning of your upkeep, you lose 1 life.\"",
        ),
    ],
    // Only a creature can block, so this is "can't block" as long as it is one.
    block_rules: &[attach::enchanted_creature_cant_block],
    delayed: &[triggered(triggers::YOUR_UPKEEP, effects::you_lose_life::<1>, "At the beginning of your upkeep, you lose 1 life.")],
    ..oracle::CLAWING_TORMENT
};
