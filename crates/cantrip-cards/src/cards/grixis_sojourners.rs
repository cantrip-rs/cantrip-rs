use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card and when this creature dies, you may exile target card from a graveyard." Two triggered abilities of one
/// effect (CR 603.1): each chooses its target as it goes on the stack, any player's graveyard, and asks as it resolves (CR 608.2d).
/// Dying, this creature is itself a card in a graveyard by then.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{B}"), "Cycling {2}{B} ({2}{B}, Discard this card: Draw a card.)"),
        triggered(triggers::YOU_CYCLE_THIS_CARD, effects::may_exile_first_target, "When you cycle this card, you may exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
        triggered(triggers::THIS_DIES, effects::may_exile_first_target, "When this creature dies, you may exile target card from a graveyard.")
            .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::GRIXIS_SOJOURNERS
};
