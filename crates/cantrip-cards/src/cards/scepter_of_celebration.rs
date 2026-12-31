use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create that many 1/1 green and white Citizen creature tokens" (CR 111.4, 510.2): as many as the combat damage dealt, `data[0]`
/// of the equipped-creature damage trigger.
fn create_that_many_citizens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CITIZEN, item.data[0])?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, triggers::equipped_creature_deals_combat_damage_to_player),
            create_that_many_citizens,
            "Whenever equipped creature deals combat damage to a player, create that many 1/1 green and white Citizen creature tokens.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_trample, "Equipped creature gets +2/+0 and has trample."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 0>, "Equipped creature gets +2/+0 and has trample.").continues(),
    ],
    ..oracle::SCEPTER_OF_CELEBRATION
};
