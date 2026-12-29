use cantrip_api::*;
use cantrip_mechanics::replacements::{EXILE_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{damage_target, effects, targets};
use cantrip_oracle as oracle;

/// "Blitz of the Thunder-Raptor deals damage to target creature or planeswalker equal to the number of instant and sorcery cards
/// in your graveyard. If that creature or planeswalker would die this turn, exile it instead." The cards are counted as the spell
/// resolves (CR 608.2h), while it is still on the stack. The second sentence is about the target, so it applies even if Blitz
/// deals no damage to it (the 2020-04-17 ruling).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = targets::object(g, item, 0) else { return Ok(()) };
    let amount = effects::instant_and_sorcery_cards_in_graveyard(&*g, item.controller).max(0) as u32;
    damage_target(g, item, 0, amount);
    g.end_sentence();
    exile_if_it_would_die(g, item, 0, target);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_OR_PLANESWALKER], effect),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If that creature or planeswalker would die this turn, exile it instead.")],
    ..oracle::BLITZ_OF_THE_THUNDER_RAPTOR
};
