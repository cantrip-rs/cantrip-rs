use cantrip_api::*;
use cantrip_mechanics::triggers::{NONCREATURE_SPELL_YOU_CAST, THIS_DIES};
use cantrip_mechanics::{effects, library};
use cantrip_oracle as oracle;

/// Flying is a core keyword read from its characteristics.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, |g, item| library::put_what_this_became_on_the_bottom(g, item).map(drop), "When Chaos dies, put it on the bottom of its owner's library.")],
    ..oracle::CHAOS_THE_ENDLESS
};

/// The return works only from the graveyard (CR 113.6m), where the card is not a creature.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(NONCREATURE_SPELL_YOU_CAST, |g, item| effects::surveil(g, item, 1), "Whenever you cast a noncreature spell, surveil 1."),
        ability(
            cost("{3}{B}{B}{R}{R}"),
            effects::put_this_card_onto_battlefield_transformed,
            "{3}{B}{B}{R}{R}: Return this card from your graveyard to the battlefield transformed. Activate only as a sorcery.",
        )
        .from(ZoneKind::Graveyard)
        .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::GARLAND_KNIGHT_OF_CORNELIA
};
