use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card, Elf creatures get +2/+2 until end of turn." (CR 611.2c, 613.4c): every Elf creature on the battlefield
/// as the trigger resolves, whoever controls it, gets +2/+2 until end of turn. Cycling is CR 702.29a.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{G}{G}"), "Cycling {2}{G}{G} ({2}{G}{G}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::all_creatures_of_subtype_get_and_gain_until_end_of_turn::<{ lands::sub(Subtype::Elf) }, 2, 2, 0>,
            "When you cycle this card, Elf creatures get +2/+2 until end of turn.",
        ),
    ],
    ..oracle::GEMPALM_STRIDER
};
