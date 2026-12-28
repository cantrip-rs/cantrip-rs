use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, lands, permanents_with_subtype_you_control, targets};
use cantrip_oracle as oracle;

/// "Target player discards a card for each Swamp you control" (CR 701.9a, 109.5): the Swamps the spell's controller controls as it
/// resolves, Swamp a word of its text (CR 612.2).
fn target_player_discards_for_each_swamp(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let swamp = lands::word(g, item.object, lands::sub(Subtype::Swamp));
    let swamps = permanents_with_subtype_you_control(g, item.controller, swamp) as u32;
    discard_chosen(g, player, item.object, swamps)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_discards_for_each_swamp),
    ..oracle::MIND_SLUDGE
};
