use cantrip_api::*;
use cantrip_mechanics::library::object_has_name;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose a card name, then target player mills a card. If a card with the chosen name was milled this way, you draw two cards.
/// Otherwise, you draw a card." (CR 201.4, 701.17a): a card has the name if any one of its
/// names is it, as a split card's halves (CR 709.4a), and is milled this way even if a replacement effect put it somewhere else.
fn choose_a_name_mill_a_card_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let name = effects::name_a_card(g, item, NameKind::ANY, None)?;
    let milled = g.mill_result(player, 1).milled;
    g.end_sentence();
    let named = name.is_some_and(|name| milled.iter().any(|&card| object_has_name(g, card, name)));
    effects::draw(g, item, if named { 2 } else { 1 })
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], choose_a_name_mill_a_card_and_draw), ..oracle::PREDICT };
