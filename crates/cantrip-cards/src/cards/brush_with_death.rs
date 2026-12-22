use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::replacements::BUYBACK;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target opponent loses 2 life. You gain 2 life." (CR 119.3): the opponent loses 2 life and the controller gains 2 life.
fn opponent_loses_two_you_gain_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_loses_life_you_gain_life(g, item, 2)
}

/// "Buyback {2}{B}{B} (You may pay an additional {2}{B}{B} as you cast this spell. If you do, put this card into your hand as
/// it resolves.)" (CR 702.27a): the buyback cost is paid, so BUYBACK sends the card to its owner's hand instead of the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], opponent_loses_two_you_gain_two),
    kicker: kicker(mana("{2}{B}{B}")),
    replacements: &[BUYBACK],
    ..oracle::BRUSH_WITH_DEATH
};
