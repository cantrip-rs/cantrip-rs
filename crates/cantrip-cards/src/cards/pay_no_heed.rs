use cantrip_api::*;
use cantrip_mechanics::prevention;
use cantrip_oracle as oracle;

/// "Prevent all damage a source of your choice would deal this turn" (CR 615.1, 609.7a): the chosen source is asked on
/// resolution, and the effect is about that source for the rest of the turn.
fn prevent_all_from_a_chosen_source(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(source) = prevention::choose_source(g, item, prevention::SOURCE)? {
        let kind = EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::All };
        g.add_effect(item.object, source, kind, Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_all_from_a_chosen_source),
    granted_preventions: &[prevention::FROM_CHOSEN_SOURCE.text("Prevent all damage a source of your choice would deal this turn.")],
    ..oracle::PAY_NO_HEED
};
