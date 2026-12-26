use cantrip_api::*;
use cantrip_mechanics::{effects, vote};
use cantrip_oracle as oracle;

/// "If sickness gets more votes, creatures your opponents control get -2/-2 until end of turn. If psychosis gets more votes or
/// the vote is tied, each opponent discards two cards."
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if vote::first_option_wins(g, item, &CARD)? {
        return effects::creatures_your_opponents_control_get::<-2, -2>(g, item);
    }
    effects::each_opponent_discards_cards::<2>(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["sickness", "psychosis"], ..oracle::BITE_OF_THE_BLACK_ROSE };
