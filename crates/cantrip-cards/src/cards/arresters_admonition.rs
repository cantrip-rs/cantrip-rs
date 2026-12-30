use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand." Addendum: "If you cast this spell during your main phase, draw a card." Whether it was
/// cast in your main phase is recorded as it is cast (CR 601.2i, 505.1); a copy was never cast, so it draws nothing.
fn return_target_creature_and_draw_if_cast_in_your_main_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let in_main_phase = history::you_cast_it_and_the_fact_held(g, item.object, item.controller);
    effects::return_first_target_to_hand(g, item)?;
    if in_main_phase {
        g.end_sentence();
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], return_target_creature_and_draw_if_cast_in_your_main_phase),
    cast_fact: Some(history::cast_during_your_main_phase),
    ..oracle::ARRESTERS_ADMONITION
};
