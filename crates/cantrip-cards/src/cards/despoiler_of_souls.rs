use cantrip_api::*;
use cantrip_mechanics::{effects, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[ability(
        cost("{B}{B}").and(exile_from_graveyard_of(2, filters::creature)),
        effects::return_this_card_to_battlefield,
        "{B}{B}, Exile two other creature cards from your graveyard: Return this card from your graveyard to the battlefield.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::DESPOILER_OF_SOULS
};
