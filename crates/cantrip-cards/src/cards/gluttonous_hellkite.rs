use cantrip_api::*;
use cantrip_mechanics::next_creature_counter::spell_enters;
use cantrip_mechanics::{casualty, each_player_sacrifices, triggers};
use cantrip_oracle as oracle;

/// "When you cast this spell, each player sacrifices X creatures. This creature enters with two +1/+1 counters on it for each
/// creature sacrificed this way" (CR 107.3a, 701.21a, 101.4, 614.1c): X is the spell's, countered or not (the ruling), and the
/// number is of the creatures sacrificed, not X. It is kept on the effect about the spell (`Query::replacement_value`), which
/// applies as the spell becomes a permanent.
fn each_player_sacrifices_x_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = casualty::x(g, item);
    let sacrificed = each_player_sacrifices(g, item.object, x, |q, id| q.chars(id).is(CardType::Creature))?.len() as u32;
    let card = item.ability.card;
    g.add_effect(
        item.object,
        item.object,
        EffectKind::Replacement { card, index: 0, to: Target::None, into: Target::None, value: sacrificed },
        Duration::EndOfTurn,
    );
    Ok(())
}

/// "This creature enters with two +1/+1 counters on it for each creature sacrificed this way" (CR 122.6, 614.1c).
fn two_counters_for_each(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &mut Proposal) {
    if let Proposal::ZoneChange(z) = proposal {
        z.counters[CounterKind::PlusOne as usize] += 2 * q.replacement_value() as i32;
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        each_player_sacrifices_x_creatures,
        "When you cast this spell, each player sacrifices X creatures. This creature enters with two +1/+1 counters on it for each creature sacrificed this way.",
    )],
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        spell_enters,
        two_counters_for_each,
        "enters with two +1/+1 counters for each creature sacrificed this way",
    )
    .text("This creature enters with two +1/+1 counters on it for each creature sacrificed this way.")],
    ..oracle::GLUTTONOUS_HELLKITE
};
