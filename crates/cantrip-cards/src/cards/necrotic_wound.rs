use cantrip_api::*;
use cantrip_mechanics::replacements::{EXILE_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{creature_cards_in_graveyard, pump, targets};
use cantrip_oracle as oracle;

/// Undergrowth: "Target creature gets -X/-X until end of turn, where X is the number of creature cards in your graveyard" (CR 608.2h,
/// 611.2a): X is counted once, as the spell resolves, in its controller's graveyard (CR 109.5). The exile replacement is made after
/// the -X/-X and before any state-based action (CR 614.1a, 704.3), so it covers the death that the -X/-X causes too.
fn shrink_by_creature_cards_and_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = creature_cards_in_graveyard(g, item.controller) as i32;
    pump(g, item.object, creature, -x, -x);
    g.end_sentence();
    exile_if_it_would_die(g, item, 0, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], shrink_by_creature_cards_and_exile),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If that creature would die this turn, exile it instead.")],
    ..oracle::NECROTIC_WOUND
};
