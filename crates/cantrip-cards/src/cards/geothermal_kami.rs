use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "You may return an enchantment you control to its owner's hand. If you do, you gain 3 life" (CR 608.2d, 118.12): the enchantment
/// is chosen as the ability resolves, or none, and the life follows only a choice to return one.
fn may_return_an_enchantment_then_gain_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_return_one_you_control_to_hand(g, item, |q, id| q.chars(id).is(CardType::Enchantment))? {
        effects::gain_life(g, item, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_return_an_enchantment_then_gain_three,
        "When this creature enters, you may return an enchantment you control to its owner's hand. If you do, you gain 3 life.",
    )],
    ..oracle::GEOTHERMAL_KAMI
};
