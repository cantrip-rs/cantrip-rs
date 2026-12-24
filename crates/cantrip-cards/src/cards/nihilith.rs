use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, triggers};
use cantrip_oracle as oracle;

const IN_EXILE: ZoneKinds = ZoneKinds::of(&[ZoneKind::Exile]);

const MAY_REMOVE: Question = Question::new(
    "Nihilith",
    "remove a time counter from {source}?",
    "Whenever a card is put into an opponent's graveyard",
    "Remove",
    "Don't",
);

/// "You may remove a time counter from this card" (CR 117.3): asked of its controller, then one comes off if they say so.
fn may_remove_a_time_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_REMOVE))? {
        g.remove_counters(item.object, CounterKind::Time, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD.functions_in(IN_EXILE),
            may_remove_a_time_counter,
            "Whenever a card is put into an opponent's graveyard from anywhere, if this card is suspended, you may remove a time counter from this card.",
        )
        .condition(suspend::suspended),
        suspend::ability(mana("{1}{B}"), "Suspend 7\u{2014}{1}{B}"),
    ],
    suspend: Some(SuspendDef { count: 7, cost: mana("{1}{B}") }),
    ..oracle::NIHILITH
};
