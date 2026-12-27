use cantrip_api::*;
use cantrip_mechanics::{devoid, hand, targets};
use cantrip_oracle as oracle;

/// "When you cast this spell, if {C} wasn't spent to cast it" (CR 603.4, 107.4c): no colorless mana was spent on any part of its cost.
fn cast_without_colorless_mana(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, .. } if *spell == source && q.obj(source).spent.get(Mana::C) == 0 => Fired::PLAIN,
        _ => None,
    }
}

/// "Target opponent may put a creature card from their hand onto the battlefield" (CR 608.2d): under that player's control.
fn target_opponent_may_put_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        hand::may_put_onto_battlefield(g, player, item.object, |c| c.is(CardType::Creature))?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_this_spell_is_cast(cast_without_colorless_mana),
        target_opponent_may_put_a_creature,
        "When you cast this spell, if {C} wasn't spent to cast it, target opponent may put a creature card from their hand onto the battlefield.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::WUMPUS_ABERRATION
};
