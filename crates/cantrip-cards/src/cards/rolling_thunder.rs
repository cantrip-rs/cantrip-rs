use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The total to divide as the spell is cast (CR 601.2d): X.
fn rolling_thunder_deals_x_divided_total(_: &dyn Query, _: &Asker, x: u32) -> u32 {
    x
}

/// "Rolling Thunder deals X damage divided as you choose among any number of targets." (CR 120.3, 601.2c, 601.2d): any
/// number of targets, zero included, and the shares of X are announced as the spell is cast.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, TargetSpec::ANY_NUMBER)], effects::damage_divided_among_targets),
    divide: Some(Divide { total: TargetSpec::COUNTED, reads: Some(rolling_thunder_deals_x_divided_total) }),
    ..oracle::ROLLING_THUNDER
};
