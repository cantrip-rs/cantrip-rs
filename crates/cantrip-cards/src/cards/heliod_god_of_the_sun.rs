use cantrip_api::*;
use cantrip_mechanics::{devotion, statics::{have_vigilance, other_creatures_you_control}, tokens};
use cantrip_oracle as oracle;

/// The 2/1 white Cleric enchantment creature token with no abilities (CR 111.4). Only Heliod makes it, so it is defined here.
pub static CLERIC_2_1_WHITE_ENCHANTMENT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Enchantment, CardType::Creature]),
    power: Some(2),
    toughness: Some(1),
    ..token!(Cleric)
};

/// Indestructible is a core keyword. "As long as your devotion to white is less than five, Heliod isn't a creature" is the
/// Gods' shared static (CR 700.5, 613.1d). "Other creatures you control have vigilance" is given in layer 6 (CR 613.1f) to
/// the other creatures you control, not to Heliod itself. "{2}{W}{W}: Create a 2/1 white Cleric enchantment creature token"
/// is an activated ability that makes one token each time it resolves (CR 111.1, 602.2).
pub static CARD: CardDef = CardDef {
    statics: &[
        devotion::not_a_creature_below::<{ 1 << Color::White as u8 }, 5>(
            "As long as your devotion to white is less than five, Heliod isn't a creature.",
        ),
        static_ability(
            Layer::Ability,
            other_creatures_you_control,
            have_vigilance,
            "Other creatures you control have vigilance.",
        ),
    ],
    abilities: &[ability(
        cost("{2}{W}{W}"),
        |g, item| {
            tokens::create(g, item.controller, &CLERIC_2_1_WHITE_ENCHANTMENT, 1)?;
            Ok(())
        },
        "{2}{W}{W}: Create a 2/1 white Cleric enchantment creature token.",
    )],
    ..oracle::HELIOD_GOD_OF_THE_SUN
};

pub static EXTRA: &[&CardDef] = &[&CLERIC_2_1_WHITE_ENCHANTMENT];
