use cantrip_api::*;
use cantrip_mechanics::lands::enters_tapped_unless_you_control_a_legendary_creature;
use cantrip_mechanics::tokens;
use cantrip_mechanics::TAP_AN_UNTAPPED_CREATURE;
use cantrip_oracle as oracle;

/// "{T}: Add {G}." is a mana ability (CR 605.1a). "{1}{G}, {T}, Tap an untapped creature you control: Create a Food token."
/// taps one creature its controller chooses as part of the cost, summoning sick or not (CR 118.3, 302.6); the Food is made as
/// the ability resolves (CR 111.10b).
pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_unless_you_control_a_legendary_creature),
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
        ability(
            cost("{1}{G}, {T}").and(TAP_AN_UNTAPPED_CREATURE),
            tokens::create_a_food_token,
            "{1}{G}, {T}, Tap an untapped creature you control: Create a Food token.",
        ),
    ],
    ..oracle::THE_SHIRE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
