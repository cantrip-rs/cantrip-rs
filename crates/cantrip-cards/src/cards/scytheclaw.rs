use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip, LIVING_WEAPON};
use cantrip_mechanics::effects;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        LIVING_WEAPON,
        triggered(
            EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::subject_player_loses_half_their_life,
            "Whenever equipped creature deals combat damage to a player, that player loses half their life, rounded up.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1.")],
    ..oracle::SCYTHECLAW
};

pub static EXTRA: &[&CardDef] = &[&cantrip_mechanics::tokens::GERM];
