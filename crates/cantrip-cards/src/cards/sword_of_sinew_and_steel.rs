use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{effects, protection, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature ... has protection from black and from red." (CR 702.16, layer 6): the first part of the one effect the
/// +2/+2 continues (CR 613.6).
fn protection_from_black_and_red(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Black as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Red as u8 }>(view, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            effects::destroy_each_target,
            "Whenever equipped creature deals combat damage to a player, destroy up to one target planeswalker and up to one target artifact.",
        )
        .targets(&[targets::PLANESWALKER.between(0, 1), targets::ARTIFACT.between(0, 1)]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, protection_from_black_and_red, "Equipped creature has protection from black and from red."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2.").continues(),
    ],
    ..oracle::SWORD_OF_SINEW_AND_STEEL
};
