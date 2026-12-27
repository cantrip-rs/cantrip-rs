use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card, Wizard creatures gain flying until end of turn." (CR 611.2c, 702.9a): every Wizard creature on the
/// battlefield as the trigger resolves, whoever controls it. Cycling is CR 702.29a.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{U}"), "Cycling {2}{U} ({2}{U}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::all_creatures_of_subtype_get_and_gain_until_end_of_turn::<
                { lands::sub(Subtype::Wizard) },
                0,
                0,
                { Keywords::of(&[Keyword::Flying]).0 },
            >,
            "When you cycle this card, Wizard creatures gain flying until end of turn.",
        ),
    ],
    ..oracle::GEMPALM_SORCERER
};
