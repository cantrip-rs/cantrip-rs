use cantrip_api::*;
use cantrip_mechanics::{effects, raid};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::CantBlock]),
    abilities: &[ability(
        cost("{1}{B}"),
        effects::return_this_card_to_battlefield,
        "Raid \u{2014} {1}{B}: Return this card from your graveyard to the battlefield. Activate only if you attacked this turn.",
    )
    .from(ZoneKind::Graveyard)
    .condition(raid::you_attacked_this_turn)],
    ..oracle::BLOODSOAKED_CHAMPION
};
