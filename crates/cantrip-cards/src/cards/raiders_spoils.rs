use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "You may pay 1 life. If you do, draw a card." (CR 118.12, 119.4), asked as the ability resolves.
fn may_pay_a_life_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_pay_to_draw(g, item, Cost::pay_life(1))
}

/// "Creatures you control get +1/+0." (CR 613.4c). "Whenever a Warrior you control deals combat damage to a player, ..." (CR
/// 510.2, 603.2): one trigger for each Warrior and player, the type read through this card's words (CR 612.2).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::your_creatures, statics::plus_pt::<1, 0>, "Creatures you control get +1/+0.")],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Warrior) }>),
        may_pay_a_life_to_draw,
        "Whenever a Warrior you control deals combat damage to a player, you may pay 1 life. If you do, draw a card.",
    )],
    ..oracle::RAIDERS_SPOILS
};
