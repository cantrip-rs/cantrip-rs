use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Tap all creatures." (CR 701.26a): every creature on the battlefield, tapped together.
fn tap_all_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    g.tap_together(&creatures);
    Ok(())
}

/// "You may return two Islands you control to their owner's hand rather than pay this spell's mana cost." (CR 118.9)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tap_all_creatures),
    ways: &[way(
        Cost::return_to_hand(2, targets::filters::land_type::<{ lands::sub(Subtype::Island) }>),
        ZoneKind::Hand,
        "Return two Islands you control to their owner's hand",
    )],
    ..oracle::ENSNARE
};
