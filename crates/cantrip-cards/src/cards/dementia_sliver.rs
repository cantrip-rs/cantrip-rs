use cantrip_api::*;
use cantrip_mechanics::{hand::name_and_discard_random_matches, lands, statics, targets};
use cantrip_oracle as oracle;

/// "Choose a card name. Target opponent reveals a card at random from their hand. If that card has the chosen name, that player discards
/// it." (CR 701.9b, 701.20a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    name_and_discard_random_matches(g, item, opponent, 1)
}

pub static CARD: CardDef = CardDef {
    delayed: &[ability(
        TAP,
        effect,
        "{T}: Choose a card name. Target opponent reveals a card at random from their hand. If that card has the chosen name, that player discards it. Activate only during your turn.",
    )
    .targets(&[targets::OPPONENT])
    .timing(Timing::OwnTurn)],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"{T}: Choose a card name. Target opponent reveals a card at random from their hand. If that card has the chosen name, that player discards it. Activate only during your turn.\"",
    )],
    ..oracle::DEMENTIA_SLIVER
};
