use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "Face-down creatures" (CR 613.4c, 708.2a): whoever controls them, those the earlier layers leave creatures.
fn face_down_creatures(q: &dyn LayerQuery, _: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).face_down && so_far.is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, face_down_creatures, statics::plus_pt::<1, 1>, "Face-down creatures get +1/+1.")],
    abilities: &[ability(cost("{2}{U}"), effects::turn_first_target_face_up, "{2}{U}: Turn target face-down creature face up.")
        .targets(&[targets::FACE_DOWN_CREATURE])],
    ..oracle::IXIDOR_REALITY_SCULPTOR
};
