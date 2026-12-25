use cantrip_api::*;
use cantrip_mechanics::{attach::{attached_object, equip}, copy, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::AN_ABILITY_OF_EQUIPPED_CREATURE_IS_ACTIVATED,
            |g, item| copy::may_pay_to_copy_the_activated_ability(g, item, cost("{1}")),
            "Whenever an ability of equipped creature is activated, if it isn't a mana ability, you may pay {1}. If you do, copy that ability. You may choose new targets for the copy.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_haste, "Equipped creature has haste.")],
    ..oracle::BATTLEMAGES_BRACERS
};
