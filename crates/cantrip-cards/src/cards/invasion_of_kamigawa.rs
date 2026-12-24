use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Rooftop Saboteurs: "Flying. Whenever this creature deals combat damage to a player or battle, draw a card."
/// (flying comes from the JSON)
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT,
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature deals combat damage to a player or battle, draw a card.",
    )],
    ..oracle::ROOFTOP_SABOTEURS
};

/// "When this Siege enters, tap target artifact or creature an opponent controls and put a stun counter on it."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::tap_and_stun::<1>,
        "When this Siege enters, tap target artifact or creature an opponent controls and put a stun counter on it.",
    )
    .targets(&[targets::ARTIFACT_OR_CREATURE_AN_OPPONENT_CONTROLS])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_KAMIGAWA
};
