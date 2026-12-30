use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on up to one target creature. You gain 2 life. You may play an additional land this turn. Draw a card."
/// (CR 122.1a, 119.3, 305.2, 121.1): four sentences in written order; with no target chosen only the counter is left out.
fn put_a_counter_gain_2_play_an_extra_land_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    g.end_sentence();
    effects::gain_life(g, item, 2)?;
    g.end_sentence();
    effects::play_an_additional_land_this_turn(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 1)], put_a_counter_gain_2_play_an_extra_land_and_draw),
    ..oracle::SCALE_THE_HEIGHTS
};
