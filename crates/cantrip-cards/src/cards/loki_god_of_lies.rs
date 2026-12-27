use cantrip_api::*;
use cantrip_mechanics::{haste_until_end_of_turn, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a spell that targets only a single creature" (CR 115.9c, 601.2i), about that creature.
fn you_cast_a_spell_targeting_only_a_creature(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (_, player, only) = triggers::spell_cast_targeting_only_one_permanent(q, event)?;
    if player != me.controller || !q.chars(only).is(CardType::Creature) {
        return None;
    }
    Fired::about(Target::Object(only))
}

/// "Gain control of that creature until end of turn. If it's your turn, untap that creature and it gains haste until end of turn." (CR
/// 608.2c, 611.2a, 702.10).
fn trick(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if !g.is_on_battlefield(creature) {
        return Ok(());
    }
    g.gain_control(item.object, creature, item.controller, Duration::EndOfTurn);
    g.end_sentence();
    if g.state().turn.active == item.controller {
        instruction(g, |g| {
            g.untap(creature);
            haste_until_end_of_turn(g, item.object, creature);
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_spell_targeting_only_a_creature),
        trick,
        "Whenever you cast a spell that targets only a single creature, gain control of that creature until end of turn. If it's your turn, untap that creature and it gains haste until end of turn.",
    )],
    ..oracle::LOKI_GOD_OF_LIES
};
