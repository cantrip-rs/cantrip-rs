use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. It gains haste until your next turn." The creature is a
/// new object (CR 400.7) and keeps haste through the opponent's turn (CR 611.2a).
fn return_with_haste_until_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    if g.is_on_battlefield(creature) {
        let haste = EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste]));
        g.add_effect(item.object, creature, haste, Duration::UntilNextTurnOf(item.controller));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_with_haste_until_your_next_turn),
    ..oracle::BOND_OF_REVIVAL
};
