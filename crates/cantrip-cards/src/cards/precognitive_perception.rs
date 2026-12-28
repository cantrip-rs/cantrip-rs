use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Draw three cards." Addendum: "If you cast this spell during your main phase, instead scry 3, then draw three cards." (CR
/// 701.22, 121.1, 601.2i): the addendum is judged as the spell resolves, by the cast record's fact, for the player who cast it
/// alone. When it holds, the scry is done in full before the three draws, and the sentence ends in between (CR 608.2c). Otherwise
/// the spell only draws three.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::you_cast_it_and_the_fact_held(g, item.object, item.controller) {
        effects::scry(g, item, 3)?;
        g.end_sentence();
    }
    effects::draw(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    cast_fact: Some(history::cast_during_your_main_phase),
    ..oracle::PRECOGNITIVE_PERCEPTION
};
