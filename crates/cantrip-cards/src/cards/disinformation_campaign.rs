use cantrip_api::*;
use cantrip_mechanics::effects::{self, return_this_to_hand};
use cantrip_mechanics::triggers::{THIS_ENTERS, YOU_SURVEIL};
use cantrip_oracle as oracle;

/// "When this enchantment enters, you draw a card and each opponent discards a card." (CR 121.1, 701.9a): the controller draws
/// first, then each opponent chooses and discards.
fn draw_then_each_opponent_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    effects::each_opponent_discards_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            draw_then_each_opponent_discards,
            "When this enchantment enters, you draw a card and each opponent discards a card.",
        ),
        // "Whenever you surveil" (CR 701.25): it returns only from the battlefield, so the trigger is not seen from the graveyard.
        triggered(YOU_SURVEIL, return_this_to_hand, "Whenever you surveil, return this enchantment to its owner's hand."),
    ],
    ..oracle::DISINFORMATION_CAMPAIGN
};
