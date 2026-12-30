use cantrip_api::*;
use cantrip_mechanics::{library, mana};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This land enters tapped." (CR 614.1d)
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        // The mill is complete first, so a creature card it put into the graveyard can be the one returned (CR 608.2c).
        ability(
            cost("{2}{B}{B}{B}").and(TAP).and(EXILE_THIS),
            library::you_mill_then_return_a_creature_card_to_the_battlefield::<4>,
            "{2}{B}{B}{B}, {T}, Exile this land: Mill four cards, then return a creature card from your graveyard to the battlefield. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::TOMB_FORTRESS
};
