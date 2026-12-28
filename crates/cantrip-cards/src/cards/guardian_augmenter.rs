use cantrip_api::*;
use cantrip_mechanics::statics::{have_hexproof, plus_pt};
use cantrip_oracle as oracle;

/// "Commanders you control" (CR 903.3, 613.1f): every commander permanent the source's controller controls, creature or not
/// and whoever owns it (the ruling, 2021-04-16). A copy of a commander is none.
fn your_commanders(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.state().obj(affected).commander && q.controller(affected) == q.controller(source)
}

/// "Commander creatures you control": those of `your_commanders` that are creatures as the earlier layers made them.
fn your_commander_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && your_commanders(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::PtModify, your_commander_creatures, plus_pt::<2, 2>, "Commander creatures you control get +2/+2."),
        static_ability(Layer::Ability, your_commanders, have_hexproof, "Commanders you control have hexproof."),
    ],
    ..oracle::GUARDIAN_AUGMENTER
};
