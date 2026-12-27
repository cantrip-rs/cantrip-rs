use cantrip_api::*;
use cantrip_mechanics::{fight, mana, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +2/+2 until end of turn. It fights up to one target creature you don't control." (CR 611.2a,
/// 701.14): the pump comes first, so the fight is with the power it gives (CR 608.2c).
fn pump_and_fight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::pump_first_target_then_it_fights_second(g, item, 2, 2);
    Ok(())
}

/// Tanglespan Bridgeworks, the land back face (CR 712.9): "As this land enters, you may pay 3 life. If you don't, it enters
/// tapped. {T}: Add {G}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    enters: Some(mana::enters_tapped_unless_pay_three_life),
    ..oracle::TANGLESPAN_BRIDGEWORKS
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL.optional()], pump_and_fight),
    back: Some(&BACK),
    ..oracle::BRIDGEWORKS_BATTLE
};
