use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

/// "Draw two cards. Addendum: If you cast this spell during your main phase, you gain 2 life." (CR 121.1, 119.3, 601.2i). The life is
/// judged by the cast record's fact, as the spell resolves (CR 601.2i): a copy never gains it, nor does the new controller of a spell
/// taken over on the stack (CR 109.5).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    g.end_sentence();
    if history::you_cast_it_and_the_fact_held(g, item.object, item.controller) {
        g.gain_life(item.controller, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    cast_fact: Some(history::cast_during_your_main_phase),
    ..oracle::SPHINXS_INSIGHT
};
