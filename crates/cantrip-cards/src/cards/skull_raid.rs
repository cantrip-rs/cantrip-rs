use cantrip_api::*;
use cantrip_mechanics::{each_discards_cards, effects, foretell, targets};
use cantrip_oracle as oracle;

/// "Target opponent discards two cards. If fewer than two cards were discarded this way, you draw cards equal to the difference."
/// The opponent chooses the two (CR 701.9b), or discards all they have if fewer. With the target illegal nobody draws (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let discarded = each_discards_cards(g, &[opponent], item.object, 2)?;
    effects::draw(g, item, 2u32.saturating_sub(discarded.len() as u32))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], effect),
    abilities: &[foretell::ABILITY],
    foretell: Some(mana("{1}{B}")),
    ..oracle::SKULL_RAID
};
