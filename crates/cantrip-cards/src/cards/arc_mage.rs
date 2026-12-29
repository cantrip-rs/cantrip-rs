use cantrip_api::*;
use cantrip_mechanics::{damage_divided, targets};
use cantrip_oracle as oracle;

/// "{2}{R}, {T}, Discard a card: This creature deals 2 damage divided as you choose among one or two targets." (CR 601.2d):
/// the targets and each one's share are fixed as the ability is activated, and a target that has since become illegal is left out with
/// its share (CR 608.2b), as on Chandra's Pyrohelix.
fn deals_2_damage_divided(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_divided(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}").and(TAP).and(discard_cards(1)),
        deals_2_damage_divided,
        "{2}{R}, {T}, Discard a card: This creature deals 2 damage divided as you choose among one or two targets.",
    )
    .targets(&[targets::ANY.between(1, 2)])
    .divide(Divide { total: 2, reads: None })],
    ..oracle::ARC_MAGE
};
