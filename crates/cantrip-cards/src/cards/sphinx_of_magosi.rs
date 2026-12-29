use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}"),
        effects::draw_a_card_then_put_a_counter_on_this::<{ CounterKind::PlusOne as usize }>,
        "{2}{U}: Draw a card, then put a +1/+1 counter on this creature.",
    )],
    ..oracle::SPHINX_OF_MAGOSI
};
