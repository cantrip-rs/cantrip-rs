use cantrip_api::*;
use cantrip_mechanics::{each_discards_cards, effects, vote};
use cantrip_oracle as oracle;

/// "If sickness gets more votes, creatures your opponents control get -2/-2 until end of turn. If psychosis gets more votes or
/// the vote is tied, each opponent discards two cards."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if vote::first_option_wins(g, item, &CARD)? {
        return effects::creatures_your_opponents_control_get::<-2, -2>(g, item);
    }
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != item.controller).collect();
    each_discards_cards(g, &opponents, item.object, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["sickness", "psychosis"], ..oracle::BITE_OF_THE_BLACK_ROSE };
