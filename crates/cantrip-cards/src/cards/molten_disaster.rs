use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "If this spell was kicked, it has split second" (CR 702.61a, 613.1f): the spell itself, once it is kicked. A copy of it was
/// kicked too (CR 707.10).
fn split_second_if_kicked(q: &dyn LayerQuery, this: ObjectId, chars: &mut Chars) {
    if q.state().obj(this).kicked > 0 {
        statics::have_split_second(q, this, chars);
    }
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{R}")),
    statics: &[static_ability(Layer::Ability, statics::itself, split_second_if_kicked, "If this spell was kicked, it has split second.").own()],
    spell: spell(&[], effects::x_damage_to_each_creature_without_flying_and_each_player),
    ..oracle::MOLTEN_DISASTER
};
