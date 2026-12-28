use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_of_subtype_you_control, plus_pt};
use cantrip_mechanics::triggers::subtype_you_control_deal_combat_damage_to_player;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Snake) }>,
        plus_pt::<2, 2>,
        "Other Snake creatures you control get +2/+2.",
    )],
    // One trigger for each Snake and each player it dealt combat damage to (CR 510.2, 603.2).
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Snake) }>),
        effects::may_draw_a_card,
        "Whenever a Snake you control deals combat damage to a player, you may draw a card.",
    )],
    ..oracle::SESHIRO_THE_ANOINTED
};
