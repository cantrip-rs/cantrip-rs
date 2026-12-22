use cantrip_api::*;
use cantrip_mechanics::{damage_divided, targets, this_has_a_plus_one_counter};
use cantrip_oracle as oracle;

/// "This creature deals 2 damage divided as you choose among one or two targets": each target gets the share announced for it as the
/// ability was activated (CR 120.3, 601.2d).
fn deals_its_shares(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_divided(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{R}"), deals_its_shares, "{3}{R}: This creature deals 2 damage divided as you choose among one or two targets. Activate only if this creature has a +1/+1 counter on it.")
        .targets(&[targets::ANY.between(1, 2)])
        .divide(Divide { total: 2, reads: None })
        .condition(this_has_a_plus_one_counter)],
    ..oracle::SKARRGAN_HELLKITE
};
