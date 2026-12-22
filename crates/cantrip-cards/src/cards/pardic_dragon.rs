use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, triggers};
use cantrip_oracle as oracle;

const IN_EXILE: ZoneKinds = ZoneKinds::of(&[ZoneKind::Exile]);

const MAY_COUNTER: Question = Question::new(
    "Pardic Dragon",
    "put a time counter on this card?",
    "Whenever an opponent casts a spell, if this card is suspended",
    "Put a counter",
    "Don't",
);

/// "That player may put a time counter on this card" (CR 608.2d, 122.1): asked of the player who cast the spell. "If this card is
/// suspended" is the ability's condition (`suspend::suspended`, CR 603.4).
fn that_player_may_put_a_time_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(caster) = item.subject.player() else { return Ok(()) };
    if effects::ask_may(g, caster, item.object, Purpose::Ask(&MAY_COUNTER))? {
        g.add_counters(item.object, CounterKind::Time, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}"), effects::this_gets::<1, 0>, "{R}: This creature gets +1/+0 until end of turn."),
        suspend::ability(mana("{R}{R}"), "Suspend 2\u{2014}{R}{R}"),
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_spell).functions_in(IN_EXILE),
            that_player_may_put_a_time_counter,
            "Whenever an opponent casts a spell, if this card is suspended, that player may put a time counter on this card.",
        )
        .condition(suspend::suspended),
    ],
    suspend: Some(SuspendDef { count: 2, cost: mana("{R}{R}") }),
    ..oracle::PARDIC_DRAGON
};
