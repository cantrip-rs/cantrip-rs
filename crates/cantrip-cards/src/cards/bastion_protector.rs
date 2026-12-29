use cantrip_api::*;
use cantrip_mechanics::statics::{have_indestructible, plus_pt};
use cantrip_oracle as oracle;

/// "Commander creatures you control" (CR 903.3, 613.1f): every commander permanent the source's controller controls that the
/// earlier layers made a creature, whoever owns it (rulings, 2015-11-04).
fn your_commander_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && q.state().obj(affected).commander && q.controller(affected) == q.controller(source)
}

pub static CARD: CardDef = CardDef {
    // One effect in two layers (CR 613.6): the ability part first, the +2/+2 over the same creatures.
    statics: &[
        static_ability(Layer::Ability, your_commander_creatures, have_indestructible, "Commander creatures you control have indestructible."),
        static_ability(Layer::PtModify, your_commander_creatures, plus_pt::<2, 2>, "Commander creatures you control get +2/+2.").continues(),
    ],
    ..oracle::BASTION_PROTECTOR
};
