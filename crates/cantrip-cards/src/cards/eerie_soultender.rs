use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_mill::<3>, "When this creature enters, mill three cards."),
        ability(
            cost("{4}{B}").and(EXILE_THIS),
            effects::return_first_target_to_hand,
            "{4}{B}, Exile this card from your graveyard: Return another target creature card from your graveyard to your hand.",
        )
        .targets(&[targets::ANOTHER_CREATURE_CARD_IN_YOUR_GRAVEYARD])
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::EERIE_SOULTENDER
};
