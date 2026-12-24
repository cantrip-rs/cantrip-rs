use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Return this card from your graveyard to the battlefield tapped. You skip your next turn." Two sentences, followed
/// in order (CR 608.2c); the turn is skipped even if the card has left the graveyard and does not return (CR 614.10).
fn return_this_and_skip_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_this_card_to_battlefield_tapped(g, item)?;
    g.end_sentence();
    effects::you_skip_your_next_turns::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}"),
        return_this_and_skip_your_next_turn,
        "{1}{W}: Return this card from your graveyard to the battlefield tapped. You skip your next turn.",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::CHRONOSAVANT
};
