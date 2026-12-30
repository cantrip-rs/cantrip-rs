use cantrip_api::*;
use cantrip_mechanics::library::object_has_name;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose a card name, then target player mills a card. If a card with the chosen name was milled this way, you gain life equal to
/// its mana value. Draw a card." (CR 201.4, 701.17a): when a replacement effect made the mill bigger, the life is the mana values
/// of every milled card with the name together (CR 701.17d). A card that a replacement effect put somewhere else than the
/// graveyard was milled all the same.
fn choose_a_name_mill_a_card_gain_its_mana_value_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let name = effects::name_a_card(g, item, NameKind::ANY, None)?;
    let milled = g.mill_result(player, 1).milled;
    g.end_sentence();
    let named = |card: &ObjectId| name.is_some_and(|name| object_has_name(g, *card, name));
    let life = milled.into_iter().filter(named).map(|card| g.mana_value(card) as i32).sum();
    g.gain_life(item.controller, life);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], choose_a_name_mill_a_card_gain_its_mana_value_and_draw), ..oracle::LAMMASTIDE_WEAVE };
