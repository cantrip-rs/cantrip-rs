use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[ability(
        cost("{1}{B}").and(exile_from_graveyard_of(1, filters::creature)),
        effects::return_this_card_to_battlefield,
        "{1}{B}, Exile another creature card from your graveyard: Return this card from your graveyard to the battlefield.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::SCRAPHEAP_SCROUNGER
};
