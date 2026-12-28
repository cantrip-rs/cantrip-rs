use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target Dragon permanent card from your graveyard" (CR 115.1, 110.4a, 205.3).
fn dragon_permanent_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Dragon])
        && t.object().is_some_and(|id| targets::is_permanent_card(&q.chars(id)))
}

/// "Dragon creatures get +1/+1 until end of turn." (CR 611.2c): every Dragon creature on the battlefield as this resolves, whoever
/// controls it.
fn dragons_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let dragon = g.words(item.object).subtype(Subtype::Dragon);
    effects::pump_creatures_where(g, item.object, |q, id| q.chars(id).has_subtype(dragon), 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::may_return_first_target_to_battlefield,
            "When Bladewing enters, you may return target Dragon permanent card from your graveyard to the battlefield.",
        )
        .targets(&[target(dragon_permanent_card_in_your_graveyard)]),
        ability(cost("{B}{R}"), dragons_get_plus_one, "{B}{R}: Dragon creatures get +1/+1 until end of turn."),
    ],
    ..oracle::BLADEWING_THE_RISEN
};
