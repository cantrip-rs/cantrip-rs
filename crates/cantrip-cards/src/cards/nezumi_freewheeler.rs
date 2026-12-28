use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target permanent card with mana value 2 or less from a graveyard" (CR 115.1, 110.4a, 202.3): anyone's graveyard.
fn permanent_card_with_mana_value_at_most_2(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::card_in_graveyard(q, t, &targets::PERMANENT_CARD_TYPES) && matches!(t, Target::Object(id) if q.mana_value(id) <= 2)
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_TRANSFORMS,
        effects::return_first_target_to_battlefield,
        "When this creature transforms into Hideous Fleshwheeler, put target permanent card with mana value 2 or less from a graveyard onto the battlefield under your control.",
    )
    .targets(&[target(permanent_card_with_mana_value_at_most_2)])],
    ..oracle::HIDEOUS_FLESHWHEELER
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::each_player_mills::<3>, "When this creature enters, each player mills three cards."),
        ability(cost("{5}{W/P}"), effects::transform_self, "{5}{W/P}: Transform this creature. Activate only as a sorcery.").sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::NEZUMI_FREEWHEELER
};
