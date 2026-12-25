use cantrip_api::*;
use cantrip_mechanics::{hand, statics};
use cantrip_oracle as oracle;

/// "You may put a creature or Vehicle card from your hand onto the battlefield. If you put an artifact onto the battlefield
/// this way, put two +1/+1 counters on it." The card is chosen as the ability resolves (CR 608.2d); "Vehicle" is the word of
/// this card's text (CR 612.1). The counters go on the object if it is still an artifact on the battlefield, which a Vehicle always is
/// and a creature card is if it is an artifact creature (CR 205.2a); a card that left the battlefield first is not put onto
/// anything.
fn put_a_creature_or_vehicle_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vehicle = g.words(item.object).subtype(Subtype::Vehicle);
    let put = hand::may_put_onto_battlefield_judged(g, item.controller, item.object, |g, card| {
        let chars = g.chars(card);
        chars.is(CardType::Creature) || chars.has_subtype(vehicle)
    })?;
    g.end_sentence();
    if let Some(card) = put
        && g.state().obj(card).zone.is(ZoneKind::Battlefield)
        && g.chars(card).is(CardType::Artifact)
    {
        g.add_counters(card, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        statics::creatures_attacking_your_opponents,
        statics::have_trample,
        "Each creature that's attacking one of your opponents has trample.",
    )],
    abilities: &[ability(
        cost("{G}").and(TAP),
        put_a_creature_or_vehicle_card,
        "{G}, {T}: You may put a creature or Vehicle card from your hand onto the battlefield. If you put an artifact onto the battlefield this way, put two +1/+1 counters on it.",
    )],
    ..oracle::OVIYA_AUTOMECH_ARTISAN
};
