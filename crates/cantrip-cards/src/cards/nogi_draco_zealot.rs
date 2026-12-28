use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands, permanents_with_subtype_you_control, triggers};
use cantrip_oracle as oracle;

/// "If you control three or more Dragons" (CR 603.4): every permanent of yours with the creature type, the word read
/// through Nogi's text (CR 612.2).
fn you_control_three_dragons(q: &dyn Query, asker: &Asker) -> bool {
    permanents_with_subtype_you_control(q, asker.controller, q.words(asker.source).subtype(Subtype::Dragon)) >= 3
}

/// "Until end of turn, Nogi becomes a Dragon with base power and toughness 5/5 and gains flying": Dragon replaces the
/// creature types (CR 205.1a), the base power and toughness set in layer 7b (CR 613.4b); one instruction (CR 608.2c).
fn become_a_dragon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.object;
    if !g.is_on_battlefield(me) {
        return Ok(());
    }
    let dragon = g.words(me).subtype(Subtype::Dragon);
    instruction(g, |g| {
        g.add_effect(me, me, EffectKind::SetCreatureType(dragon), Duration::EndOfTurn);
        g.add_effect(me, me, EffectKind::SetPt(5, 5), Duration::EndOfTurn);
        g.add_effect(me, me, EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying])), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    cost_changes: &[cost_reduction::subtype_spells_you_cast::<1, { lands::sub(Subtype::Dragon) }>],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        become_a_dragon,
        "Whenever Nogi attacks, if you control three or more Dragons, until end of turn, Nogi becomes a Dragon with base power and toughness 5/5 and gains flying.",
    )
    .condition(you_control_three_dragons)],
    ..oracle::NOGI_DRACO_ZEALOT
};
