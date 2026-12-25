use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, each opponent discards a card. For each opponent who can't, you gain 4 life." (CR 701.9a, 119.3): the
/// opponents who could not discard are those with no cards in hand (or whom a rule forbids), judged before the discards. The life
/// is gained at once, 4 for each of them.
fn each_opponent_discards_and_you_gain_4_for_each_who_cant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cant = effects::each_opponent_discards_a_card_and_those_who_cant(g, item)?;
    if !cant.is_empty() {
        g.gain_life(item.controller, 4 * cant.len() as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, each_opponent_discards_and_you_gain_4_for_each_who_cant, "When this creature enters, each opponent discards a card. For each opponent who can't, you gain 4 life.")],
    ..oracle::CRUEL_GRIMNARCH
};
