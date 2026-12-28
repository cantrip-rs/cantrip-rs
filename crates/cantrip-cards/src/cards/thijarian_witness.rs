use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature dies, if it was attacking or blocking alone" (CR 603.4, 603.10a, 506.5): any player's creature, judged as
/// it last was on the battlefield, so two attackers that die together were not alone. What it was can't change afterwards, so the
/// "if" is not asked again.
fn another_creature_dies_alone_in_combat(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let died = triggers::dying(q, me.source, triggers::Which::Another, event, |q, id| {
        q.chars(id).is(CardType::Creature) && q.was_alone_in_combat(id)
    })?;
    Fired::about(Target::Object(died))
}

/// "Exile it and investigate" (CR 400.7e, 701.16a): the card is exiled from the graveyard it went to, if it is still there, and the Clue
/// is made either way.
fn exile_it_and_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(died) = item.subject.object() {
        let cards = g.found_all_after_move(died);
        g.exile_all(&cards);
    }
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_creature_dies_alone_in_combat),
        exile_it_and_investigate,
        "Bear Witness — Whenever another creature dies, if it was attacking or blocking alone, exile it and investigate.",
    )],
    ..oracle::THIJARIAN_WITNESS
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
