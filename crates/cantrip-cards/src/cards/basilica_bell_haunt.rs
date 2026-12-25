use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent discards a card and you gain 3 life." (CR 701.9, 119.3): the discards are one
/// event, then the life is gained.
fn each_opponent_discards_and_you_gain_3(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_discards_a_card(g, item)?;
    effects::gain_life_amount::<3>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, each_opponent_discards_and_you_gain_3, "When this creature enters, each opponent discards a card and you gain 3 life.")],
    ..oracle::BASILICA_BELL_HAUNT
};
