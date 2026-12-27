use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "When you cycle this card, Soldier creatures get +1/+1 and gain first strike until end of turn." (CR 611.2c, 613.4c, 702.7a): every Soldier
/// creature on the battlefield as the trigger resolves, whoever controls it. Cycling is CR 702.29a.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{2}{W}"), "Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::all_creatures_of_subtype_get_and_gain_until_end_of_turn::<
                { lands::sub(Subtype::Soldier) },
                1,
                1,
                { Keywords::of(&[Keyword::FirstStrike]).0 },
            >,
            "When you cycle this card, Soldier creatures get +1/+1 and gain first strike until end of turn.",
        ),
    ],
    ..oracle::GEMPALM_AVENGER
};
