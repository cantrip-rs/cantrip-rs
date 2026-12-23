use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, select};
use cantrip_oracle as oracle;

/// "When this creature enters, you may sacrifice a creature or discard a creature card. If you do, draw a card" (CR 608.2c-d,
/// 701.9, 701.21): the controller may give up a creature, or a creature card from hand, and only then draws. Declining draws nothing.
fn may_sacrifice_a_creature_or_discard_a_creature_card_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_sacrifice_or_discard(g, item.controller, item.object, CardType::Creature, select::CREATURE_CARD)? {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_sacrifice_a_creature_or_discard_a_creature_card_to_draw,
        "When this creature enters, you may sacrifice a creature or discard a creature card. If you do, draw a card.",
    )],
    labels: &["Sacrifice a creature", "Discard a creature card", "Neither"],
    ..oracle::CRYPT_LURKER
};
