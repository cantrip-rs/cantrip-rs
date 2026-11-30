use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{2}{W}{B}, {T}: Creatures you control gain deathtouch and lifelink until end of turn." is an activated ability that is not
/// a mana ability (CR 605.1a): it uses the stack, and only the creatures its controller controls as it resolves gain the
/// keywords (CR 611.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{2}{W}{B}, {T}"),
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch, Keyword::Lifelink]).0 }>,
            "{2}{W}{B}, {T}: Creatures you control gain deathtouch and lifelink until end of turn.",
        ),
    ],
    ..oracle::VAULT_OF_THE_ARCHANGEL
};
