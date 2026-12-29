use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Discard a card at random: This creature gains first strike and haste until end of turn." (CR 602.2, 611.2a): the
/// random discard is the cost; both keywords are granted to this creature until the end of the turn.
fn gains_first_strike_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::FirstStrike);
        effects::gain_until_end_of_turn(g, item.object, item.object, Keyword::Haste);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards_at_random(1),
        gains_first_strike_and_haste,
        "Discard a card at random: This creature gains first strike and haste until end of turn.",
    )],
    ..oracle::DWARVEN_STRIKE_FORCE
};
