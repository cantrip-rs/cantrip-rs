use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as this permanent is a creature" (CR 611.3a): this permanent itself, by the card types the earlier layers left it. As a
/// bestowed Aura it has no prowess of its own, so a noncreature spell triggers only the enchanted creature's.
fn itself_while_a_creature(_: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    source == affected && so_far.is(CardType::Creature)
}

/// Bestow {1}{U} (CR 702.103): as an Aura, the enchanted creature gets +1/+1 (CR 613.4c) and has prowess (CR 613.1f, 702.108a).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::TRITON_WAVEBREAKER);

pub static CARD: CardDef = CardDef {
    delayed: &[triggers::PROWESS],
    statics: &[
        static_ability(Layer::Ability, itself_while_a_creature, statics::grant_delayed_ability, "As long as this permanent is a creature, it has prowess."),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1."),
        static_ability(Layer::Ability, attach::attached_object, statics::grant_delayed_ability, "Enchanted creature has prowess."),
    ],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{1}{U}"),
    ..oracle::TRITON_WAVEBREAKER
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
