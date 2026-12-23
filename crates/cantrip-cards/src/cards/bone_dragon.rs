use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{B}{B}").and(exile_from_graveyard(7)),
        effects::return_this_card_to_battlefield_tapped,
        "{3}{B}{B}, Exile seven other cards from your graveyard: Return this card from your graveyard to the battlefield tapped.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::BONE_DRAGON
};
