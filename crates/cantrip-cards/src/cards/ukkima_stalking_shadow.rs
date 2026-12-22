use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_LEAVES;
use cantrip_mechanics::{damage_target, effects, partner_with, targets};
use cantrip_oracle as oracle;

/// "It deals X damage to target player and you gain X life, where X is its power" (CR 120.3, 119.3, 608.2h): the power Ukkima last had
/// on the battlefield, a negative one being no damage and no life (CR 107.1b). The life is not what the damage dealt: it is gained
/// even if the damage is prevented.
fn damage_and_gain_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = targets::power_or_last_known(g, item.object).max(0) as i32;
    damage_target(g, item, 0, power as u32);
    effects::gain_life(g, item, power)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Cazur, Ruthless Stalker", "Partner with Cazur, Ruthless Stalker (When this creature enters, target player may put Cazur into their hand from their library, then shuffle.)"),
        triggered(THIS_LEAVES, damage_and_gain_its_power, "When Ukkima leaves the battlefield, it deals X damage to target player and you gain X life, where X is its power.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::UKKIMA_STALKING_SHADOW
};
