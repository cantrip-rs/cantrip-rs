use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers::{CAST_THIS_SPELL, THIS_LEAVES}};
use cantrip_oracle as oracle;

/// "Noncreature, nonland permanent an opponent controls with mana value 4 or less" (CR 115.1, 202.3).
fn noncreature_nonland_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::nonland_permanent_an_opponent_controls_with_mana_value_at_most::<4>(q, asker, t)
        && matches!(t, Target::Object(id) if !q.chars(id).is(CardType::Creature))
}

/// "Exile up to one target ... permanent. If you do, Thief of Existence gains "When this creature leaves the battlefield, ..."" (CR
/// 608.2c, 611.2a, 400.7a): the spell gains the ability, and keeps it as the creature it becomes. Nothing was exiled with no target
/// chosen, and an illegal target keeps the ability from resolving at all (CR 608.2b).
fn exile_it_and_gain_the_drawback(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile(permanent);
    g.end_sentence();
    let granted = AbilityRef::delayed(g.card_id(&CARD), 0);
    g.add_effect(item.object, item.object, EffectKind::AddAbility(granted), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        CAST_THIS_SPELL,
        exile_it_and_gain_the_drawback,
        "When you cast this spell, exile up to one target noncreature, nonland permanent an opponent controls with mana value 4 or less. If you do, Thief of Existence gains \"When this creature leaves the battlefield, target opponent draws a card.\"",
    )
    .targets(&[up_to_one(noncreature_nonland_permanent)])],
    delayed: &[triggered(THIS_LEAVES, effects::first_target_player_draws::<1>, "When this creature leaves the battlefield, target opponent draws a card.").targets(&[targets::OPPONENT])],
    ..oracle::THIEF_OF_EXISTENCE
};
