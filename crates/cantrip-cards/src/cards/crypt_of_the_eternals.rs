use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this land enters, you gain 1 life. {T}: Add {C}. {1}, {T}: Add {U}, {B}, or {R}." (CR 119.3, 605.1a): the life on entering, a
/// colorless tap, and a second mana ability that costs {1} besides tapping, which adds one color of the three, chosen as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::gain_life_amount::<1>, "When this land enters, you gain 1 life."),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}, {T}"), add_one_of(&[Color::Blue, Color::Black, Color::Red]), "{1}, {T}: Add {U}, {B}, or {R}."),
    ],
    ..oracle::CRYPT_OF_THE_ETERNALS
};
