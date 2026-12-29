use cantrip_api::*;
use cantrip_mechanics::{copy, delayed, history, targets, triggers};
use cantrip_oracle as oracle;

fn create_x_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = 1 + history::instants_and_sorceries_cast_this_turn(g, item.controller);
    let copies = vec![(g.copiable_values(creature), item.controller); x];
    copy::create_token_copies_with_haste_exiled_at_end_step(g, item, &copies, 0)
}

/// X is one plus the instant and sorcery spells her controller has cast this turn, counted as the ability resolves (CR 608.2h). The tokens
/// are created together; their haste is not copiable, and one delayed trigger exiles them all (CR 603.7).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        create_x_copies,
        "At the beginning of combat on your turn, create X tokens that are copies of another target creature you control, where X is one plus the number of instant and sorcery spells you've cast this turn. They gain haste. Exile them at the beginning of the next end step.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile them at the beginning of the next end step.")],
    ..oracle::RIONYA_FIRE_DANCER
};
