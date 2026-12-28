use cantrip_api::*;
use cantrip_mechanics::{effects, lands, mana};
use cantrip_oracle as oracle;

/// "Five Hundred Year Diary enters tapped." (CR 614.1d): the shared tapped entry.
/// "{T}: Add {U} for each Clue you control." (CR 106.4): the Diary is itself a Clue (its type line is "Book Clue", a subtype,
/// CR 205.3), so it counts itself. "{2}, Sacrifice Five Hundred Year Diary: Draw a card." (CR 602.2, 701.21): the Parcel Myr shape.
pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[
        mana_ability(
            TAP,
            add_by(mana::add_for_each_subtype_you_control::<{ Mana::U as u8 }, { lands::sub(Subtype::Clue) }>),
            "{T}: Add {U} for each Clue you control.",
        ),
        ability(cost("{2}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, Sacrifice Five Hundred Year Diary: Draw a card."),
    ],
    ..oracle::FIVE_HUNDRED_YEAR_DIARY
};
