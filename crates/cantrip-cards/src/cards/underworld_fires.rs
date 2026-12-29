use cantrip_api::*;
use cantrip_mechanics::replacements::{EXILE_INSTEAD_OF_DYING, exile_if_it_would_die};
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Underworld Fires deals 1 damage to each creature and each planeswalker. If a permanent dealt damage this way would die this
/// turn, exile it instead." (CR 120.3, 614.1a, 700.4): all the damage is one event, and the permanents dealt some are read from
/// it, so one whose damage was prevented dies as usual.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    effects::damage_each_creature_and_planeswalker(g, item, 1);
    let dealt = history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    instruction(g, |g| {
        for permanent in dealt {
            exile_if_it_would_die(g, item, 0, permanent);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    granted_replacements: &[EXILE_INSTEAD_OF_DYING.text("If a permanent dealt damage this way would die this turn, exile it instead.")],
    ..oracle::UNDERWORLD_FIRES
};
