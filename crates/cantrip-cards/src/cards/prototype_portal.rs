use cantrip_api::*;
use cantrip_mechanics::copy::{create_token_copy_of_exiled_card, exiled_card_mana_value};
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{hand, triggers::{a_card_is_exiled_with_this, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// Imprint (CR 607.2a): "you may exile an artifact card from your hand", exiled with this artifact. Up to one.
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::exile_from_your_hand_with(g, item, Selection::of(select::up_to(1), &[select::ARTIFACT]).called("artifact card"))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, imprint, "Imprint \u{2014} When this artifact enters, you may exile an artifact card from your hand."),
        // "X is the mana value of that card" (CR 107.3c): defined by the text, so not announced.
        ability(cost("{X}").and(TAP), create_token_copy_of_exiled_card,
            "{X}, {T}: Create a token that's a copy of the exiled card. X is the mana value of that card.")
            .x_is(exiled_card_mana_value)
            .condition(a_card_is_exiled_with_this),
    ],
    ..oracle::PROTOTYPE_PORTAL
};
