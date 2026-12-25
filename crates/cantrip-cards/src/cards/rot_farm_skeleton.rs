use cantrip_api::*;
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 509.1b)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[ability(
        cost("{2}{B}{G}").and(library::mill_cost(4)),
        effects::return_this_card_to_battlefield,
        "{2}{B}{G}, Mill four cards: Return this card from your graveyard to the battlefield. Activate only as a sorcery.",
    )
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    ..oracle::ROT_FARM_SKELETON
};
