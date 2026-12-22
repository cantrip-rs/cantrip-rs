use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Target player draws four cards, then discards three cards. If you cast this spell during your main phase, instead that player
/// draws four cards, then discards two cards." Whether it was cast then is recorded as it is cast (CR 601.2i); a copy was never
/// cast, so it discards three.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let in_main_phase = history::you_cast_it_and_the_fact_held(g, item.object, item.controller);
    effects::target_player_draws_then_discards(g, item, 0, 4, if in_main_phase { 2 } else { 3 })
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    cast_fact: Some(history::cast_during_your_main_phase),
    ..oracle::CAREFUL_CONSIDERATION
};
