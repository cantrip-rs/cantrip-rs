use cantrip_api::*;
use cantrip_mechanics::{cards_at_random_from_hand, effects, library, targets};
use cantrip_oracle as oracle;

/// "Choose a card name, then reveal a card at random from your hand. If that card has the chosen name, this artifact deals 2
/// damage to any target." (CR 201.4, 701.9b, 701.20a, 608.2c): the name is chosen before the card is, even with an empty hand
/// (the 2008-08-01 ruling); the target was chosen as the ability was activated.
fn name_then_reveal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(name) = effects::name_a_card(g, item, NameKind::ANY, None)? else { return Ok(()) };
    g.end_sentence();
    let shown = cards_at_random_from_hand(g, item.controller, 1);
    g.reveal(item.controller, &shown);
    g.end_sentence();
    if shown.iter().any(|&card| library::object_has_name(g, card, name)) {
        effects::damage_first_target::<2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}, {T}"),
        name_then_reveal,
        "{3}, {T}: Choose a card name, then reveal a card at random from your hand. If that card has the chosen name, this artifact deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::CURSED_SCROLL
};
