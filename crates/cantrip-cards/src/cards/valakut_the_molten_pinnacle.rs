use cantrip_api::*;
use cantrip_mechanics::{effects, lands, mana, targets};
use cantrip_oracle as oracle;

/// "You may have this land deal 3 damage to any target." The intervening "if" is checked again as the ability resolves (CR
/// 603.4), and the choice is made then (CR 608.2d, the 2009-10-01 ruling).
fn may_deal_3_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !lands::five_others_of_that_land_type::<{ lands::sub(Subtype::Mountain) }>(g, item) {
        return Ok(());
    }
    effects::may_have_this_deal_n_damage_to_target::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, lands::land_type_you_control_enters_with_five_others::<{ lands::sub(Subtype::Mountain) }>),
            may_deal_3_damage,
            "Whenever a Mountain you control enters, if you control at least five other Mountains, you may have this land deal 3 damage to any target.",
        )
        .targets(&[targets::ANY]),
        mana_ability(TAP, add(Mana::R), "{T}: Add {R}."),
    ],
    ..oracle::VALAKUT_THE_MOLTEN_PINNACLE
};
