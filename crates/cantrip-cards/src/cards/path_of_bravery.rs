use cantrip_api::*;
use cantrip_mechanics::effects::gain_life_for_each_attacking_creature;
use cantrip_mechanics::statics::{self, plus_pt};
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ATTACKS;
use cantrip_oracle as oracle;

/// Creatures you control, while your life total is at least your starting life total.
fn your_creatures_at_starting_life_or_more(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::life_above_starting_life(q, source) >= 0 && statics::your_creatures(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        your_creatures_at_starting_life_or_more,
        plus_pt::<1, 1>,
        "As long as your life total is greater than or equal to your starting life total, creatures you control get +1/+1.",
    )],
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_ATTACKS,
        gain_life_for_each_attacking_creature,
        "Whenever one or more creatures you control attack, you gain life equal to the number of attacking creatures.",
    )
    .once_per_batch()],
    ..oracle::PATH_OF_BRAVERY
};
