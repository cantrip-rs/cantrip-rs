use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Flying is a core keyword. Channel (CR 207.2c): each ability is activated from the hand by discarding the card, and a card
/// can't be discarded without a legal target (CR 601.2c, the ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        ability(cost("{2}{G}").and(DISCARD_THIS), effects::return_first_target_to_hand, "Channel \u{2014} {2}{G}, Discard this card: Return target card from your graveyard to your hand.")
            .targets(&[targets::CARD_IN_YOUR_GRAVEYARD])
            .from(ZoneKind::Hand),
        ability(cost("{1}{U}").and(DISCARD_THIS), effects::return_first_target_to_hand, "Channel \u{2014} {1}{U}, Discard this card: Return target creature to its owner's hand.")
            .targets(&[targets::CREATURE])
            .from(ZoneKind::Hand),
    ],
    ..oracle::COLOSSAL_SKYTURTLE
};
