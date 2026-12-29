use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{3}{G}{G}: Create a 3/3 green Beast creature token." An activated ability with no timing restriction (CR 602.5).
/// "{3}{G}{G}, Exile this card from your graveyard: Create a 3/3 green Beast creature token." functions only in the owner's
/// graveyard (CR 113.6m); the exile is a cost (CR 602.2), so the card is exiled even if the ability is countered (CR 701.6a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{G}{G}"), tokens::create_a_3_3_beast, "{3}{G}{G}: Create a 3/3 green Beast creature token."),
        ability(
            cost("{3}{G}{G}").and(EXILE_THIS),
            tokens::create_a_3_3_beast,
            "{3}{G}{G}, Exile this card from your graveyard: Create a 3/3 green Beast creature token.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::SOUL_OF_ZENDIKAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];
