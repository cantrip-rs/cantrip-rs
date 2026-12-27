use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "A creature with power 4 or greater", as the cost is paid (CR 601.2h, 208.1).
fn big_creature(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) && chars.power.is_some_and(|p| p >= 4)
}

/// "Search your library for a Dinosaur creature card, put it onto the battlefield, then shuffle. It gains indestructible
/// until your next turn." (CR 701.23, 611.2a): what entered gains it, after the shuffle.
fn order(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::CREATURE_CARD.with(select::subtype_card(Subtype::Dinosaur)).called("Dinosaur creature");
    let found = library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    g.end_sentence();
    instruction(g, |g| {
        for creature in found {
            g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Indestructible])), Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "As an additional cost to cast this spell, sacrifice a creature with power 4 or greater." (CR 601.2h)
    additional_cost: Some(sacrifice(1, big_creature)),
    spell: spell(&[], order),
    ..oracle::SAVAGE_ORDER
};
