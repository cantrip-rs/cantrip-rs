use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, if you cast it, counter target spell. If that spell is countered this way, exile it instead of putting
/// it into its owner's graveyard, then you may cast it without paying its mana cost." (CR 603.6a, 701.6a, 118.9): a spell that
/// can't be countered stays on the stack and isn't cast, and the free cast is made as this resolves or not at all (CR 608.2g).
fn counter_and_recast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    g.counter_to(spell, CounterTo::Exile);
    if let Some(card) = g.found_after_move(spell)
        && g.obj(card).zone.is(ZoneKind::Exile)
    {
        effects::may_cast_without_paying(g, item.controller, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, counter_and_recast, "When this creature enters, if you cast it, counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard, then you may cast it without paying its mana cost.")
        .targets(&[targets::SPELL])
        .condition(triggers::if_you_cast_it)],
    ..oracle::TRANSCENDENT_DRAGON
};
