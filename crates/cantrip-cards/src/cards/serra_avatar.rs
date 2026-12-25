use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE};
use cantrip_oracle as oracle;

/// "Serra Avatar's power and toughness are each equal to your life total" (CR 613.4a, layer 7a, 604.3): a characteristic-defining
/// ability, so it sets the printed */* from the controller's life total, read again each time the layers are asked, in every
/// zone. A life total below 0 is the power and toughness as it is (CR 107.1b).
fn power_and_toughness_are_your_life_total(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let life = q.state().player(q.controller(source)).life;
    chars.power = Some(life);
    chars.toughness = Some(life);
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_your_life_total,
        "Serra Avatar's power and toughness are each equal to your life total.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE,
        effects::shuffle_this_into_its_owners_library,
        "When Serra Avatar is put into a graveyard from anywhere, shuffle it into its owner's library.",
    )],
    ..oracle::SERRA_AVATAR
};
