use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// "Target legendary creature card from your graveyard" (CR 115.1, 205.4a).
fn legendary_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && matches!(t, Target::Object(id) if q.chars(id).supertypes.legendary)
}

/// "Return target legendary creature card from your graveyard to the battlefield. Put your choice of a first strike, vigilance, or
/// lifelink counter on it." (CR 608.2d, 122.1b): the kind is chosen as this resolves, once it has returned; one that didn't enter gets
/// none.
fn return_it_with_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    if !g.is_on_battlefield(creature) {
        return Ok(());
    }
    g.end_sentence();
    let this = item.ability.card;
    let kind = match choose::one_of(g, item.controller, item.object, vec![Label::Card(this, 0), Label::Card(this, 1), Label::Card(this, 2)])? {
        0 => CounterKind::FirstStrike,
        1 => CounterKind::Vigilance,
        _ => CounterKind::Lifelink,
    };
    g.add_counters(creature, kind, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::destroy_all_creatures, "I \u{2014} Destroy all creatures."),
        chapter(
            2,
            return_it_with_a_counter,
            "II \u{2014} Return target legendary creature card from your graveyard to the battlefield. Put your choice of a first strike, vigilance, or lifelink counter on it.",
        )
        .targets(&[target(legendary_creature_card_in_your_graveyard)]),
    ],
    labels: &["First strike counter", "Vigilance counter", "Lifelink counter"],
    ..oracle::THE_NIGHT_OF_THE_DOCTOR
};
