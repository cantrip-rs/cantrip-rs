use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "... are Forest lands in addition to their other types" (CR 205.1b, layer 4): the land type and the Forest subtype are added and
/// every other type kept. The Forest subtype gives the mana ability of a basic Forest (CR 305.6), read through the source's text.
fn forest_land_too(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.types = chars.types.with(CardType::Land);
    chars.subtypes = chars.subtypes.with(q.words(source).subtype(Subtype::Forest));
}

/// "Ashaya's power and toughness are each equal to the number of lands you control." (CR 613.4a, 604.3): a characteristic-defining
/// ability, so it applies in every zone. Nontoken creatures you control that are Forest lands count as lands, Ashaya included.
pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            lands::power_and_toughness_are_lands_you_control,
            "Ashaya's power and toughness are each equal to the number of lands you control.",
        )
        .lost_pt(0, 0),
        static_ability(
            Layer::Type,
            statics::nontoken_creatures_you_control,
            forest_land_too,
            "Nontoken creatures you control are Forest lands in addition to their other types. (They're still affected by summoning sickness.)",
        ),
    ],
    ..oracle::ASHAYA_SOUL_OF_THE_WILD
};
