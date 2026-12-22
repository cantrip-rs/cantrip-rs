use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// A blue creature (CR 105.2), its color word read as this spell's text has it now (CR 612.2).
fn blue_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

/// "Target creature gains shroud until end of turn and can't be blocked this turn." One instruction; "can't be blocked" is no
/// ability it gains, so it outlasts the creature losing its abilities (CR 113.1a, 611.2c).
fn veil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Shroud])), Duration::EndOfTurn);
        g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], veil),
    splice: Some(Splice::onto_arcane(return_to_hand(1, blue_creature))),
    ..oracle::VEIL_OF_SECRECY
};
