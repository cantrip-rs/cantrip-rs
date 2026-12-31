use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 0/0 green and blue Fractal creature token. Put a +1/+1 counter on each Fractal you control"
/// (CR 111.1, 122.1, 608.2c): the token is made first, then a +1/+1 counter goes on every Fractal the controller has, the new one among
/// them and the ones already there. The counters go on as the ability resolves, before any state-based check (CR 704.5f), so the 0/0
/// lives.
fn create_a_fractal_then_counter_each_fractal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FRACTAL, 1)?;
    g.end_sentence();
    effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Fractal) }>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_a_fractal_then_counter_each_fractal,
        "When this creature enters, create a 0/0 green and blue Fractal creature token. Put a +1/+1 counter on each Fractal you control.",
    )],
    ..oracle::BIOMATHEMATICIAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::FRACTAL];
